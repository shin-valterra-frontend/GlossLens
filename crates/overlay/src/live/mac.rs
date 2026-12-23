//! macOS: the desktop through ScreenCaptureKit. The app itself is left out of the picture, or the glass would show itself.
use super::{Access, Area, Shot};
use block2::RcBlock;
use dispatch2::DispatchQueue;
use objc2::{define_class, msg_send, rc::Retained, runtime::ProtocolObject, AnyThread, DefinedClass};
use objc2_app_kit::NSWorkspace;
use objc2_core_graphics::*;
use objc2_core_media::{CMSampleBuffer, CMTime};
use objc2_core_video::*;
use objc2_foundation::{NSArray, NSError, NSObject, NSObjectProtocol};
use objc2_screen_capture_kit::*;
use std::sync::{atomic::{AtomicBool, AtomicU32, Ordering::*}, Arc, Mutex};

pub struct Live { pub shot: Arc<Mutex<Shot>>, area: Arc<Mutex<Area>>, run: Arc<Run>, frames: Arc<AtomicU32> }
/// The capture is opened in the background, so it may appear after `Live` is made, or not at all.
#[derive(Default)]
struct Run { stream: Mutex<Option<Held>>, over: AtomicBool, dead: AtomicBool, why: Mutex<String>, screen: Mutex<Option<[f64; 5]>> }
struct Held(Retained<SCStream>, #[allow(dead_code)] Retained<Eye>);
unsafe impl Send for Held {}       // ScreenCaptureKit may be called from any thread
impl Run { fn fail(&self, e: String) { *self.why.lock().unwrap() = e; self.dead.store(true, Relaxed); } }

struct Look { shot: Arc<Mutex<Shot>>, area: Arc<Mutex<Area>>, frames: Arc<AtomicU32>, run: Arc<Run>, org: (i32, i32), wake: Box<dyn Fn() + Send> }
define_class!(
    #[unsafe(super(NSObject))]
    #[name = "GlossLensEye"]
    #[ivars = Look]
    struct Eye;
    unsafe impl NSObjectProtocol for Eye {}
    unsafe impl SCStreamOutput for Eye {
        #[unsafe(method(stream:didOutputSampleBuffer:ofType:))]
        fn output(&self, _: &SCStream, b: &CMSampleBuffer, kind: SCStreamOutputType) { if kind == SCStreamOutputType::Screen { unsafe { self.see(b); } } }
    }
    unsafe impl SCStreamDelegate for Eye {
        #[unsafe(method(stream:didStopWithError:))]
        fn stopped(&self, _: &SCStream, e: &NSError) { self.ivars().run.fail(e.localizedDescription().to_string()); }
    }
);
impl Eye {
    fn new(l: Look) -> Retained<Self> { let this = Self::alloc().set_ivars(l); unsafe { msg_send![super(this), init] } }
    unsafe fn see(&self, b: &CMSampleBuffer) {
        let l = self.ivars(); let Some(p) = b.image_buffer() else { return };      // nothing changed on the screen
        if CVPixelBufferLockBaseAddress(&p, CVPixelBufferLockFlags::ReadOnly) != 0 { return; }
        let (fw, fh, row, from) = (CVPixelBufferGetWidth(&p) as i32, CVPixelBufferGetHeight(&p) as i32, CVPixelBufferGetBytesPerRow(&p), CVPixelBufferGetBaseAddress(&p) as *const u8);
        let a = *l.area.lock().unwrap(); let (x0, y0) = ((a[0] - l.org.0).clamp(0, fw), (a[1] - l.org.1).clamp(0, fh)); let (x1, y1) = ((a[0] - l.org.0 + a[2]).clamp(0, fw), (a[1] - l.org.1 + a[3]).clamp(0, fh));
        let (w, h) = (x1 - x0, y1 - y0); let mut px = vec![];
        if w > 0 && h > 0 && !from.is_null() { px.reserve((w * h * 4) as usize); for y in y0..y1 { px.extend_from_slice(std::slice::from_raw_parts(from.add(y as usize * row + x0 as usize * 4), w as usize * 4)); } }
        CVPixelBufferUnlockBaseAddress(&p, CVPixelBufferLockFlags::ReadOnly);
        if px.is_empty() { return; }
        l.shot.lock().unwrap().put([x0 + l.org.0, y0 + l.org.1, w, h], px); l.frames.fetch_add(1, Relaxed); (l.wake)();
    }
}

/// Physical pixels for each point of a display.
fn scale(id: CGDirectDisplayID) -> f64 { let m = CGDisplayCopyDisplayMode(id); let (px, pt) = (CGDisplayMode::pixel_width(m.as_deref()), CGDisplayMode::width(m.as_deref())); if pt == 0 { 1.0 } else { px as f64 / pt as f64 } }
fn holds(s: &[f64; 5], a: Area) -> bool { let (x, y) = ((a[0] + a[2] / 2) as f64 / s[4], (a[1] + a[3] / 2) as f64 / s[4]); x >= s[0] && x < s[0] + s[2] && y >= s[1] && y < s[1] + s[3] }

impl Live {
    /// Starts on the display that holds the middle of `area`. `wake` runs after every new picture.
    pub fn start(area: Area, wake: impl Fn() + Send + 'static) -> Result<Self, String> {
        if !CGPreflightScreenCaptureAccess() { return Err("no permission to see the screen".into()); }
        let (shot, area, frames, run) = (Arc::new(Mutex::new(Shot::default())), Arc::new(Mutex::new(area)), Arc::new(AtomicU32::new(0)), Arc::new(Run::default()));
        let look = Mutex::new(Some((shot.clone(), area.clone(), frames.clone(), run.clone(), Box::new(wake) as Box<dyn Fn() + Send>)));
        let got = RcBlock::new(move |c: *mut SCShareableContent, e: *mut NSError| unsafe {
            let Some((shot, area, frames, run, wake)) = look.lock().unwrap().take() else { return };
            let Some(c) = c.as_ref() else { return run.fail(e.as_ref().map_or("no screen".into(), |e| e.localizedDescription().to_string())) };
            let a = *area.lock().unwrap(); let screens = c.displays();
            let all: Vec<_> = screens.iter().map(|d| { let f = d.frame(); let z = [f.origin.x, f.origin.y, f.size.width, f.size.height, scale(d.displayID())]; (d, z) }).collect();
            let Some((d, z)) = all.iter().find(|x| holds(&x.1, a)).or(all.first()) else { return run.fail("no display".into()) };
            let us: Vec<_> = c.applications().iter().filter(|p| p.processID() as u32 == std::process::id()).collect();
            if us.is_empty() { return run.fail("the app is not listed yet".into()); }
            let filter = SCContentFilter::initWithDisplay_excludingApplications_exceptingWindows(SCContentFilter::alloc(), d, &NSArray::from_retained_slice(&us), &NSArray::new());
            let conf = SCStreamConfiguration::new(); conf.setWidth((z[2] * z[4]) as usize); conf.setHeight((z[3] * z[4]) as usize); conf.setPixelFormat(kCVPixelFormatType_32BGRA);
            conf.setMinimumFrameInterval(CMTime::new(1, 30)); conf.setShowsCursor(false); conf.setQueueDepth(3);
            let eye = Eye::new(Look { shot, area, frames, run: run.clone(), org: ((z[0] * z[4]) as i32, (z[1] * z[4]) as i32), wake });
            let s = SCStream::initWithFilter_configuration_delegate(SCStream::alloc(), &filter, &conf, Some(ProtocolObject::from_ref(&*eye)));
            if let Err(e) = s.addStreamOutput_type_sampleHandlerQueue_error(ProtocolObject::from_ref(&*eye), SCStreamOutputType::Screen, Some(&DispatchQueue::new("glosslens.glass", None))) { return run.fail(e.localizedDescription().to_string()); }
            *run.screen.lock().unwrap() = Some(*z); let r2 = run.clone();
            s.startCaptureWithCompletionHandler(Some(&RcBlock::new(move |e: *mut NSError| if let Some(e) = e.as_ref() { r2.fail(e.localizedDescription().to_string()) })));
            let mut held = run.stream.lock().unwrap();
            if run.over.load(Relaxed) { s.stopCaptureWithCompletionHandler(None); } else { *held = Some(Held(s, eye)); }
        });
        unsafe { SCShareableContent::getShareableContentExcludingDesktopWindows_onScreenWindowsOnly_completionHandler(false, true, &got); }
        Ok(Self { shot, area, run, frames })
    }
    /// Moves the area. Returns false when it is now on another display, or the capture ended, and must be started again.
    pub fn follow(&self, a: Area) -> bool { *self.area.lock().unwrap() = a; !self.run.dead.load(Relaxed) && self.run.screen.lock().unwrap().is_none_or(|z| holds(&z, a)) }
    pub fn frames(&self) -> u32 { self.frames.load(Relaxed) }
    /// Why it ended, once.
    pub fn trouble(&self) -> Option<String> { Some(std::mem::take(&mut *self.run.why.lock().unwrap())).filter(|s| !s.is_empty()) }
}
impl Drop for Live { fn drop(&mut self) {
    let mut s = self.run.stream.lock().unwrap(); self.run.over.store(true, Relaxed); if let Some(h) = s.take() { unsafe { h.0.stopCaptureWithCompletionHandler(None); } }
} }

pub fn accessibility() -> Access {
    let w = NSWorkspace::sharedWorkspace(); Access { motion: !w.accessibilityDisplayShouldReduceMotion(), contrast: w.accessibilityDisplayShouldIncreaseContrast() }
}
