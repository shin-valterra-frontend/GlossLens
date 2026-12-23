//! M0 WGC probe: capture the primary monitor, copy only a caption-sized region, report FPS,
//! frame age and copy volume. Also checks that a WDA_EXCLUDEFROMCAPTURE window is invisible to WGC.
//!   m0-wgc [--secs S] [--w W --h H] [--exclude-test]
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::*;
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Performance::*;
use windows::Win32::System::WinRT::Direct3D11::*;
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::System::WinRT::*;
use windows::Win32::UI::WindowsAndMessaging::*;

unsafe extern "system" fn wndproc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT { DefWindowProcW(h, m, w, l) }
fn pump(d: Duration) { unsafe {
    let t = Instant::now(); let mut m = MSG::default();
    while t.elapsed() < d { while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); }
        std::thread::sleep(Duration::from_millis(2)); }
}}

fn main() -> Result<()> { unsafe {
    RoInitialize(RO_INIT_MULTITHREADED)?;
    let a: Vec<String> = std::env::args().collect();
    let num = |k: &str, d: u32| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)?.parse().ok()).unwrap_or(d);
    let (w, h, secs) = (num("--w", 960), num("--h", 220), num("--secs", 5));
    let (mut dev, mut ctx) = (None, None);
    D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None,
        D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx))?;
    let (dev, ctx) = (dev.unwrap(), ctx.unwrap());
    let _ = ctx.cast::<ID3D11Multithread>()?.SetMultithreadProtected(true);
    let rt: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&dev.cast::<IDXGIDevice>()?)?.cast()?;
    let mon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
    let interop: IGraphicsCaptureItemInterop = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
    let item: GraphicsCaptureItem = interop.CreateForMonitor(mon)?;
    let size = item.Size()?;
    println!("monitor {}x{}, region {w}x{h}", size.Width, size.Height);
    let access = GraphicsCaptureAccess::RequestAccessAsync(GraphicsCaptureAccessKind::Borderless).and_then(|o| o.join());
    println!("borderless access: {access:?}");
    let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&rt, DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, size)?;
    let sess = pool.CreateCaptureSession(&item)?;
    println!("border off: {:?}, cursor off: {:?}", sess.SetIsBorderRequired(false), sess.SetIsCursorCaptureEnabled(false));
    let mk = |usage, bind: u32, cpu: u32| -> Result<ID3D11Texture2D> {
        let d = D3D11_TEXTURE2D_DESC { Width: w, Height: h, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: usage, BindFlags: bind, CPUAccessFlags: cpu, MiscFlags: 0 };
        let mut t = None; dev.CreateTexture2D(&d, None, Some(&mut t))?; Ok(t.unwrap()) };
    let small = mk(D3D11_USAGE_DEFAULT, D3D11_BIND_SHADER_RESOURCE.0 as u32, 0)?;
    let stage = mk(D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32)?;
    let (x0, y0) = (num("--x", (size.Width as u32 - w) / 2), num("--y", size.Height as u32 - h - 80));
    let bx = D3D11_BOX { left: x0, top: y0, front: 0, right: x0 + w, bottom: y0 + h, back: 1 };
    let mut fq = 0; QueryPerformanceFrequency(&mut fq)?;
    let log: Arc<Mutex<Vec<(f64, f64)>>> = Default::default(); // (arrival ms, age ms)
    let (l2, c2, s2) = (log.clone(), ctx.clone(), small.clone());
    pool.FrameArrived(&TypedEventHandler::new(move |p: Ref<Direct3D11CaptureFramePool>, _| {
        let f = p.as_ref().unwrap().TryGetNextFrame()?;
        let mut q = 0; QueryPerformanceCounter(&mut q)?;
        let now = q as f64 * 1000.0 / fq as f64;
        let t: ID3D11Texture2D = f.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()?;
        c2.CopySubresourceRegion(&s2, 0, 0, 0, 0, &t, 0, Some(&bx)); c2.Flush();
        l2.lock().unwrap().push((now, now - f.SystemRelativeTime()?.Duration as f64 / 1e4));
        f.Close()
    }))?;
    if let Some(ms) = a.iter().position(|x| x == "--min-ms").and_then(|i| a.get(i + 1)?.parse::<i64>().ok()) {
        println!("min update interval {ms} ms: {:?}", sess.SetMinUpdateInterval(windows::Foundation::TimeSpan { Duration: ms * 10_000 }));
    }
    sess.StartCapture()?;
    let mean = || -> Result<[u32; 3]> {
        ctx.CopyResource(&stage, &small);
        let mut m = D3D11_MAPPED_SUBRESOURCE::default(); ctx.Map(&stage, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
        let mut s = [0u64; 3];
        for y in 0..h as usize { let r = std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), w as usize * 4);
            for p in r.chunks(4) { for k in 0..3 { s[k] += p[2 - k] as u64; } } }
        ctx.Unmap(&stage, 0); Ok(s.map(|v| (v / (w * h) as u64) as u32)) };
    if a.iter().any(|x| x == "--exclude-test") {
        let hi = GetModuleHandleW(None)?.into();
        let wc = WNDCLASSW { lpfnWndProc: Some(wndproc), hInstance: hi, lpszClassName: w!("m0ov"),
            hbrBackground: CreateSolidBrush(COLORREF(0x00FF00FF)), ..Default::default() };
        RegisterClassW(&wc);
        let hw = CreateWindowExW(WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            w!("m0ov"), w!(""), WS_POPUP, x0 as i32, y0 as i32, w as i32, h as i32, None, None, Some(hi), None)?;
        SetLayeredWindowAttributes(hw, COLORREF(0), 255, LWA_ALPHA)?;
        for (name, aff) in [("normal", WDA_NONE), ("WDA_EXCLUDEFROMCAPTURE", WDA_EXCLUDEFROMCAPTURE)] {
            println!("affinity {name}: {:?}", SetWindowDisplayAffinity(hw, aff));
            let _ = ShowWindow(hw, SW_SHOWNOACTIVATE); pump(Duration::from_millis(700));
            println!("  captured mean RGB under a solid magenta overlay: {:?}", mean()?);
            let _ = ShowWindow(hw, SW_HIDE); pump(Duration::from_millis(200));
        }
        println!("  no overlay: {:?}", mean()?);
    } else {
        std::thread::sleep(Duration::from_secs(secs as u64));
        let v = log.lock().unwrap().clone();
        let mut gaps: Vec<f64> = v.windows(2).map(|p| p[1].0 - p[0].0).collect(); gaps.sort_by(f64::total_cmp);
        let mut age: Vec<f64> = v.iter().map(|p| p.1).collect(); age.sort_by(f64::total_cmp);
        let q = |x: &[f64], p: f64| x.get(((x.len() as f64 - 1.0) * p) as usize).copied().unwrap_or(f64::NAN);
        println!("frames {} = {:.1} fps; gap p50 {:.1} p99 {:.1} ms; frame age p50 {:.1} p99 {:.1} ms; mean RGB {:?}",
            v.len(), v.len() as f64 / secs as f64, q(&gaps, 0.5), q(&gaps, 0.99), q(&age, 0.5), q(&age, 0.99), mean()?);
    }
    sess.Close()?; pool.Close()?;
    Ok(())
}}
