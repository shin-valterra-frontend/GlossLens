//! What is behind the window, taken from the screen with Windows Graphics Capture.
//! WGC always captures the whole monitor; only the part behind the glass is copied out, about 30 times a second.
use std::sync::{atomic::{AtomicU32, Ordering::*}, Arc, Mutex};
use windows::core::*;
use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::Graphics::Capture::*;
use windows::Graphics::DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::{Direct3D::*, Direct3D11::*, Dxgi::{Common::*, IDXGIDevice}, Gdi::*};
use windows::Win32::System::WinRT::{Direct3D11::*, Graphics::Capture::IGraphicsCaptureItemInterop};
use windows::Win32::UI::WindowsAndMessaging::*;

/// A rectangle of the desktop: left, top, width, height in physical pixels.
pub type Area = [i32; 4];
/// Latest picture: where it was taken and its BGRA pixels, tightly packed.
#[derive(Default)]
pub struct Shot { pub area: Area, pub px: Vec<u8>, pub dark_frames: u32 }

pub struct Live { pub shot: Arc<Mutex<Shot>>, area: Arc<Mutex<Area>>, mon: HMONITOR, sess: GraphicsCaptureSession, pool: Direct3D11CaptureFramePool, frames: Arc<AtomicU32> }

/// Keeps the window out of every screen capture, or the glass would show itself.
pub fn hide_from_capture(h: HWND, hide: bool) -> bool { unsafe { SetWindowDisplayAffinity(h, if hide { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE }).is_ok() } }

/// Windows 11 draws a thin light line around every window while it is active. Ours is much larger than the card, so it has to go.
pub fn no_frame(h: HWND) -> bool { unsafe {
    use windows::Win32::Graphics::Dwm::*;
    let (none, square) = (0xFFFF_FFFEu32 /* DWMWA_COLOR_NONE */, DWMWCP_DONOTROUND);
    let _ = DwmSetWindowAttribute(h, DWMWA_WINDOW_CORNER_PREFERENCE, &square as *const _ as *const _, 4);
    DwmSetWindowAttribute(h, DWMWA_BORDER_COLOR, &none as *const _ as *const _, 4).is_ok()
} }

impl Live {
    /// Starts on the monitor that holds the middle of `area`. `wake` runs after every new picture.
    pub fn start(area: Area, wake: impl Fn() + Send + 'static) -> Result<Self> { unsafe {
        let (mut dev, mut ctx) = (None, None);
        D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx))?;
        let (dev, ctx) = (dev.unwrap(), ctx.unwrap()); let _ = ctx.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);
        let rt: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&dev.cast::<IDXGIDevice>()?)?.cast()?;
        let mon = Self::monitor(area); let mut mi = MONITORINFO { cbSize: 40, ..Default::default() }; let _ = GetMonitorInfoW(mon, &mut mi); let org = (mi.rcMonitor.left, mi.rcMonitor.top);
        let item: GraphicsCaptureItem = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?.CreateForMonitor(mon)?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&rt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, item.Size()?)?;
        let sess = pool.CreateCaptureSession(&item)?;
        let _ = GraphicsCaptureAccess::RequestAccessAsync(GraphicsCaptureAccessKind::Borderless).and_then(|o| o.join());
        let _ = (sess.SetIsBorderRequired(false), sess.SetIsCursorCaptureEnabled(false), sess.SetMinUpdateInterval(TimeSpan { Duration: 330_000 }));
        let (shot, area, frames) = (Arc::new(Mutex::new(Shot::default())), Arc::new(Mutex::new(area)), Arc::new(AtomicU32::new(0)));
        let (s2, a2, f2) = (shot.clone(), area.clone(), frames.clone()); let stage: Mutex<Option<(u32, u32, ID3D11Texture2D)>> = Mutex::new(None);
        pool.FrameArrived(&TypedEventHandler::new(move |p: Ref<Direct3D11CaptureFramePool>, _| {
            let f = p.as_ref().unwrap().TryGetNextFrame()?; let size = f.ContentSize()?; let a = *a2.lock().unwrap();
            let (x0, y0) = ((a[0] - org.0).clamp(0, size.Width), (a[1] - org.1).clamp(0, size.Height));
            let (x1, y1) = ((a[0] - org.0 + a[2]).clamp(0, size.Width), (a[1] - org.1 + a[3]).clamp(0, size.Height));
            let (w, h) = ((x1 - x0) as u32, (y1 - y0) as u32); if w == 0 || h == 0 { return f.Close(); }
            let mut st = stage.lock().unwrap();
            if st.as_ref().is_none_or(|s| s.0 != w || s.1 != h) {
                let d = D3D11_TEXTURE2D_DESC { Width: w, Height: h, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, MiscFlags: 0 };
                let mut t = None; dev.CreateTexture2D(&d, None, Some(&mut t))?; *st = Some((w, h, t.unwrap()));
            }
            let t = &st.as_ref().unwrap().2; let full: ID3D11Texture2D = f.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()?;
            ctx.CopySubresourceRegion(t, 0, 0, 0, 0, &full, 0, Some(&D3D11_BOX { left: x0 as u32, top: y0 as u32, front: 0, right: x1 as u32, bottom: y1 as u32, back: 1 }));
            let mut m = D3D11_MAPPED_SUBRESOURCE::default(); ctx.Map(t, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
            let mut px = Vec::with_capacity((w * h * 4) as usize);
            for y in 0..h as usize { px.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), w as usize * 4)); }
            ctx.Unmap(t, 0); f.Close()?;
            let n = px.len() / 4; let sum: u64 = px.chunks_exact(4).step_by(37).map(|p| p[0].max(p[1]).max(p[2]) as u64).sum(); let black = sum < 2 * (n / 37).max(1) as u64;
            { let mut s = s2.lock().unwrap(); s.dark_frames = if black { s.dark_frames + 1 } else { 0 }; s.area = [x0 + org.0, y0 + org.1, w as i32, h as i32]; s.px = px; }
            f2.fetch_add(1, Relaxed); wake(); Ok(())
        }))?;
        sess.StartCapture()?;
        Ok(Self { shot, area, mon, sess, pool, frames })
    }}
    fn monitor(a: Area) -> HMONITOR { unsafe { MonitorFromPoint(POINT { x: a[0] + a[2] / 2, y: a[1] + a[3] / 2 }, MONITOR_DEFAULTTONEAREST) } }
    /// Moves the area. Returns false when it is now on another monitor and capture must be restarted.
    pub fn follow(&self, a: Area) -> bool { *self.area.lock().unwrap() = a; Self::monitor(a) == self.mon }
    pub fn frames(&self) -> u32 { self.frames.load(Relaxed) }
}
impl Drop for Live { fn drop(&mut self) { let _ = (self.sess.Close(), self.pool.Close()); } }

/// Windows accessibility settings that change how the overlay looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Access { pub motion: bool, pub contrast: bool }
pub fn accessibility() -> Access { unsafe {
    use windows::Win32::UI::Accessibility::*;
    let mut anim = BOOL(1); let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut anim as *mut _ as *mut _), Default::default());
    let mut hc = HIGHCONTRASTW { cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32, ..Default::default() };
    let _ = SystemParametersInfoW(SPI_GETHIGHCONTRAST, hc.cbSize, Some(&mut hc as *mut _ as *mut _), Default::default());
Access { motion: anim.as_bool(), contrast: hc.dwFlags.contains(HCF_HIGHCONTRASTON) }
}}
