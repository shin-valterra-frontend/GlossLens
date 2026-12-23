//! M0: do per-pixel transparency (wgpu DX12 + DxgiFromVisual), click-through and
//! WDA_EXCLUDEFROMCAPTURE work together in one winit window?
//! Driven by m0/test_overlay.py over stdin; prints one line per event.
//!   m0-overlay overlay   commands: through on|off, exclude on|off, fps, quit
//!   m0-overlay backdrop  a green window in another process that reports clicks
use std::{io::BufRead, sync::Arc, time::Instant};
use windows::core::w;
use windows::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::platform::windows::WindowAttributesExtWindows;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Window, WindowId, WindowLevel};

const X: i32 = 600; const Y: i32 = 400; const W: u32 = 600; const H: u32 = 200;

/// Left third clear, middle third half-transparent magenta, right third opaque blue.
const SHADER: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}
@fragment fn fs(@builtin(position) p: vec4f) -> @location(0) vec4f {
  if (p.x < 200.0) { return vec4f(0.0); }
  if (p.x < 400.0) { return vec4f(0.5, 0.0, 0.5, 0.5); }
  return vec4f(0.0, 0.0, 1.0, 1.0);
}";

struct Gpu { win: Arc<Window>, surf: wgpu::Surface<'static>, dev: wgpu::Device, q: wgpu::Queue, pipe: wgpu::RenderPipeline }
#[derive(Default)]
struct App { g: Option<Gpu>, frames: u32, since: Option<Instant> }

fn hwnd(w: &Window) -> HWND {
    match w.window_handle().unwrap().as_raw() { RawWindowHandle::Win32(h) => HWND(h.hwnd.get() as *mut _), _ => unreachable!() }
}

impl ApplicationHandler<String> for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        let a = Window::default_attributes().with_title("m0 overlay").with_decorations(false).with_transparent(true)
            .with_window_level(WindowLevel::AlwaysOnTop).with_active(false).with_skip_taskbar(true)
            .with_no_redirection_bitmap(true).with_undecorated_shadow(false)
            .with_position(PhysicalPosition::new(X, Y)).with_inner_size(PhysicalSize::new(W, H));
        let win = Arc::new(el.create_window(a).unwrap());
        let mut d = wgpu::InstanceDescriptor::new_without_display_handle();
        d.backends = wgpu::Backends::DX12;
        d.backend_options.dx12.presentation_system = wgpu::Dx12SwapchainKind::DxgiFromVisual;
        let inst = wgpu::Instance::new(d);
        let surf = inst.create_surface(win.clone()).unwrap();
        let ad = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surf), ..Default::default() })).unwrap();
        let caps = surf.get_capabilities(&ad);
        println!("adapter {} {:?}; alpha modes {:?}", ad.get_info().name, ad.get_info().backend, caps.alpha_modes);
        let (dev, q) = pollster::block_on(ad.request_device(&Default::default())).unwrap();
        let sz = win.inner_size();
        let mut c = surf.get_default_config(&ad, sz.width, sz.height).unwrap();
        c.format = wgpu::TextureFormat::Bgra8Unorm;
        c.alpha_mode = wgpu::CompositeAlphaMode::PreMultiplied;
        c.present_mode = wgpu::PresentMode::Fifo;
        surf.configure(&dev, &c);
        let m = dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None, layout: None,
            vertex: wgpu::VertexState { module: &m, entry_point: None, compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState { module: &m, entry_point: None, compilation_options: Default::default(),
                targets: &[Some(c.format.into())] }),
            primitive: Default::default(), depth_stencil: None, multisample: Default::default(), multiview_mask: None, cache: None });
        win.request_redraw();
        self.g = Some(Gpu { win, surf, dev, q, pipe });
        self.since = Some(Instant::now());
        println!("ready");
    }

    fn user_event(&mut self, el: &ActiveEventLoop, cmd: String) {
        let g = self.g.as_ref().unwrap(); let h = hwnd(&g.win);
        match cmd.trim() {
            "quit" => return el.exit(),
            "through on" => g.win.set_cursor_hittest(false).unwrap(),
            "through off" => g.win.set_cursor_hittest(true).unwrap(),
            "exclude on" => unsafe { SetWindowDisplayAffinity(h, WDA_EXCLUDEFROMCAPTURE).unwrap() },
            "exclude off" => unsafe { SetWindowDisplayAffinity(h, WDA_NONE).unwrap() },
            "fps" => { let s = self.since.replace(Instant::now()).unwrap().elapsed().as_secs_f32();
                println!("fps {:.1}", self.frames as f32 / s); self.frames = 0; return; }
            _ => {}
        }
        let (ex, mut aff) = (unsafe { GetWindowLongPtrW(h, GWL_EXSTYLE) } as u32, 0);
        unsafe { GetWindowDisplayAffinity(h, &mut aff).unwrap() };
        println!("{}: LAYERED {} TRANSPARENT {} NOREDIRECTION {} affinity {aff:#x}", cmd.trim(),
            ex & WS_EX_LAYERED.0 != 0, ex & WS_EX_TRANSPARENT.0 != 0, ex & WS_EX_NOREDIRECTIONBITMAP.0 != 0);
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        match e {
            WindowEvent::MouseInput { state: ElementState::Pressed, .. } => println!("overlay click"),
            WindowEvent::RedrawRequested => {
                let g = self.g.as_ref().unwrap();
                let t = match g.surf.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
                    o => { println!("surface {o:?}"); g.win.request_redraw(); return; }
                };
                let v = t.texture.create_view(&Default::default());
                let mut en = g.dev.create_command_encoder(&Default::default());
                { let mut p = en.begin_render_pass(&wgpu::RenderPassDescriptor { color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &v, depth_slice: None, resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } })], ..Default::default() });
                  p.set_pipeline(&g.pipe); p.draw(0..3, 0..1); }
                g.q.submit([en.finish()]); g.q.present(t);
                self.frames += 1; g.win.request_redraw();
            }
            _ => {}
        }
    }
}

unsafe extern "system" fn back_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m == WM_LBUTTONDOWN { println!("backdrop click"); return LRESULT(0); }
    if m == WM_MOUSEACTIVATE { return LRESULT(MA_NOACTIVATE as isize); }
    DefWindowProcW(h, m, w, l)
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("backdrop") { unsafe {
        let wc = WNDCLASSW { lpfnWndProc: Some(back_proc), lpszClassName: w!("m0back"),
            hbrBackground: CreateSolidBrush(COLORREF(0x0000C800)), ..Default::default() };
        RegisterClassW(&wc);
        let h = CreateWindowExW(WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW, w!("m0back"), w!(""), WS_POPUP,
            X - 50, Y - 50, W as i32 + 100, H as i32 + 100, None, None, None, None).unwrap();
        let _ = ShowWindow(h, SW_SHOWNOACTIVATE); println!("ready");
        let id = windows::Win32::System::Threading::GetCurrentThreadId();
        std::thread::spawn(move || { let _ = std::io::stdin().lock().lines().next(); let _ = PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0)); });
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() { DispatchMessageW(&m); }
        return;
    }}
    let el = EventLoop::<String>::with_user_event().build().unwrap();
    let p = el.create_proxy();
    std::thread::spawn(move || { for l in std::io::stdin().lock().lines().map_while(Result::ok) { let _ = p.send_event(l); } let _ = p.send_event("quit".into()); });
    el.run_app(&mut App::default()).unwrap();
}
