//! macOS: the mix of all other apps through ScreenCaptureKit, microphones through Core Audio.
use crate::{Rate, Src, SR};
use block2::RcBlock;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use dispatch2::DispatchQueue;
use objc2::{define_class, msg_send, rc::Retained, runtime::ProtocolObject, AnyThread, DefinedClass};
use objc2_core_audio_types::AudioBufferList;
use objc2_core_foundation::CFRetained;
use objc2_core_graphics::{CGPreflightScreenCaptureAccess, CGRequestScreenCaptureAccess};
use objc2_core_media::{CMBlockBuffer, CMSampleBuffer, CMTime};
use objc2_foundation::{NSArray, NSError, NSObject, NSObjectProtocol};
use objc2_screen_capture_kit::*;
use std::ptr::NonNull;
use std::sync::{atomic::{AtomicBool, Ordering::*}, mpsc, Arc, Mutex};
use std::time::Duration;

type Heard = Box<dyn FnMut(&[f32]) + Send>;
struct Ears { f: Mutex<Heard>, dead: Arc<AtomicBool> }
define_class!(
    #[unsafe(super(NSObject))]
    #[name = "GlossLensEar"]
    #[ivars = Ears]
    struct Ear;
    unsafe impl NSObjectProtocol for Ear {}
    unsafe impl SCStreamOutput for Ear {
        #[unsafe(method(stream:didOutputSampleBuffer:ofType:))]
        fn output(&self, _: &SCStream, b: &CMSampleBuffer, kind: SCStreamOutputType) {
            let audio = kind == SCStreamOutputType::Audio; let n = &COUNT[!audio as usize]; if n.fetch_add(1, Relaxed) == 0 { note(if audio { "first sound block" } else { "first picture" }); }
            if audio { match unsafe { samples(b) } { Some(x) => (self.ivars().f.lock().unwrap())(&x), None => if COUNT[2].fetch_add(1, Relaxed) == 0 { note("a sound block without readable samples"); } } }
        }
    }
    unsafe impl SCStreamDelegate for Ear {
        #[unsafe(method(stream:didStopWithError:))]
        fn stopped(&self, _: &SCStream, e: &NSError) { note(&format!("stopped: {}", e.localizedDescription())); self.ivars().dead.store(true, Relaxed); }
    }
);
impl Ear { fn new(e: Ears) -> Retained<Self> { let this = Self::alloc().set_ivars(e); unsafe { msg_send![super(this), init] } } }

/// Blocks of sound, pictures, and blocks that could not be read, since the start. In test runs the first of each is told on stderr.
static COUNT: [std::sync::atomic::AtomicU32; 3] = [const { std::sync::atomic::AtomicU32::new(0) }; 3];
fn note(t: &str) { if std::env::var_os("KD_EXIT").is_some() { eprintln!("sound capture: {t}"); } }

/// Stereo samples of one block. macOS hands over one buffer for each channel.
unsafe fn samples(b: &CMSampleBuffer) -> Option<Vec<f32>> {
    let mut room = [0u64; 32]; let list = room.as_mut_ptr().cast::<AudioBufferList>(); let mut block: *mut CMBlockBuffer = std::ptr::null_mut();
    // It wants exactly the size it asks for: a larger list is refused.
    let mut size = 0usize; let ask = b.audio_buffer_list_with_retained_block_buffer(&mut size, std::ptr::null_mut(), 0, None, None, 0, std::ptr::null_mut());
    if ask == 0 && size > 0 && size <= std::mem::size_of_val(&room) {
        let got = b.audio_buffer_list_with_retained_block_buffer(std::ptr::null_mut(), list, size, None, None, 1 /* 16-byte alignment */, &mut block);
        let _keep = NonNull::new(block).map(|p| CFRetained::from_raw(p));
        if got == 0 {
            let bufs = std::slice::from_raw_parts((&raw const (*list).mBuffers).cast::<objc2_core_audio_types::AudioBuffer>(), (*list).mNumberBuffers as usize);
            let ch: Vec<&[f32]> = bufs.iter().filter(|b| !b.mData.is_null()).map(|b| std::slice::from_raw_parts(b.mData as *const f32, b.mDataByteSize as usize / 4)).collect();
            return match ch[..] { [] => None, [x] if bufs[0].mNumberChannels == 2 => Some(x.to_vec()), [x] => Some(x.iter().flat_map(|v| [*v; 2]).collect()), [l, r, ..] => Some(l.iter().zip(r).flat_map(|(a, b)| [*a, *b]).collect()) };
        }
        if COUNT[2].load(Relaxed) == 0 { note(&format!("list refused, code {got}, size {size}")); }
    } else if COUNT[2].load(Relaxed) == 0 { note(&format!("size refused, code {ask}, size {size}")); }
    // The same samples straight from the block: all of the left channel, then all of the right one.
    let d = b.data_buffer()?; let n = d.data_length() / 4; let mut x = vec![0f32; n];
    if n == 0 || d.copy_data_bytes(0, n * 4, NonNull::new(x.as_mut_ptr().cast())?) != 0 { return None; }
    let (l, r) = x.split_at(n / 2); Some(l.iter().zip(r).flat_map(|(a, b)| [*a, *b]).collect())
}

/// Whether the user lets the app see the screen and hear the computer; both are one switch. `ask` makes macOS show its question.
pub fn may_capture(ask: bool) -> bool { CGPreflightScreenCaptureAccess() || (ask && CGRequestScreenCaptureAccess()) }

struct Held(Retained<SCStream>, #[allow(dead_code)] Retained<Ear>);
unsafe impl Send for Held {}       // ScreenCaptureKit may be called from any thread

fn computer(f: Heard, dead: Arc<AtomicBool>) -> Result<Held, String> {
    if !may_capture(false) { return Err("Hãy bật GlossLens trong Cài đặt hệ thống, mục Quyền riêng tư và bảo mật, Ghi màn hình. Rồi mở lại app".into()); }
    let (tx, rx) = mpsc::channel(); let once = Mutex::new(Some(Ears { f: Mutex::new(f), dead }));
    let got = RcBlock::new(move |c: *mut SCShareableContent, e: *mut NSError| unsafe {
        let Some(ears) = once.lock().unwrap().take() else { return }; let tx = tx.clone();
        let Some(c) = c.as_ref() else { let _ = tx.send(Err(e.as_ref().map_or("no sound source".into(), |e| e.localizedDescription().to_string()))); return };
        let Some(d) = c.displays().firstObject() else { let _ = tx.send(Err("no display".into())); return };
        let filter = SCContentFilter::initWithDisplay_excludingWindows(SCContentFilter::alloc(), &d, &NSArray::new());
        let conf = SCStreamConfiguration::new(); conf.setCapturesAudio(true); conf.setExcludesCurrentProcessAudio(true); conf.setSampleRate(SR as isize); conf.setChannelCount(2);
        conf.setWidth(128); conf.setHeight(72); conf.setMinimumFrameInterval(CMTime::new(1, 1));      // the picture is not used
        // Taking the pictures as well keeps macOS from complaining about frames nobody wants.
        let ear = Ear::new(ears); let s = SCStream::initWithFilter_configuration_delegate(SCStream::alloc(), &filter, &conf, Some(ProtocolObject::from_ref(&*ear)));
        let q = DispatchQueue::new("glosslens.sound", None);
        for kind in [SCStreamOutputType::Audio, SCStreamOutputType::Screen] { if let Err(e) = s.addStreamOutput_type_sampleHandlerQueue_error(ProtocolObject::from_ref(&*ear), kind, Some(&q)) { let _ = tx.send(Err(e.localizedDescription().to_string())); return; } }
        let held = Mutex::new(Some(Held(s.clone(), ear)));
        s.startCaptureWithCompletionHandler(Some(&RcBlock::new(move |e: *mut NSError| { let Some(h) = held.lock().unwrap().take() else { return };
            let _ = tx.send(match e.as_ref() { Some(e) => Err(e.localizedDescription().to_string()), None => Ok(h) }); })));
    });
    unsafe { SCShareableContent::getShareableContentWithCompletionHandler(&got); }
    rx.recv_timeout(Duration::from_secs(10)).map_err(|_| "macOS did not answer".to_string())?
}

/// The microphone macOS uses now, which is a USB one as soon as it is plugged in. `Some(name)` forces one.
fn microphone(want: Option<&str>, mut f: Heard, dead: Arc<AtomicBool>) -> Result<cpal::Stream, String> {
    let h = cpal::default_host(); let e = |e: cpal::Error| e.to_string();
    let d = match want { Some(w) => h.input_devices().map_err(e)?.find(|d| d.to_string().contains(w)), None => h.default_input_device() }.ok_or("Chưa thấy micro. Hãy cắm micro USB hoặc USB-C")?;
    let c = d.default_input_config().map_err(e)?; let n = c.channels() as usize; let mut r = Rate::new(c.sample_rate(), SR);
    let s = d.build_input_stream(c.into(), move |x: &[f32], _: &_| { let st: Vec<f32> = x.chunks_exact(n).flat_map(|c| [c[0], c[1.min(n - 1)]]).collect(); f(&r.push(&st)); },
        move |e| if gone(&e) { dead.store(true, Relaxed); }, None).map_err(e)?;
    s.play().map_err(e)?; Ok(s)
}
/// Errors after which a stream has to be opened again; others are only notices.
pub fn gone(e: &cpal::Error) -> bool { use cpal::ErrorKind::*; matches!(e.kind(), DeviceChanged | DeviceNotAvailable | StreamInvalidated | HostUnavailable) }

/// Captures stereo float blocks on a thread until `stop`. Reports why it could not start. The thread ends by itself if the device goes away.
pub fn try_capture(src: Src, stop: Arc<AtomicBool>, f: impl FnMut(&[f32]) + Send + 'static) -> Result<std::thread::JoinHandle<()>, String> {
    let (ready, wait) = mpsc::channel();
    let j = std::thread::spawn(move || {
        let dead = Arc::new(AtomicBool::new(false)); let hold = |stop: &AtomicBool| while !stop.load(Relaxed) && !dead.load(Relaxed) { std::thread::sleep(Duration::from_millis(30)); };
        match src {
            Src::Mic(n) => match microphone(n.as_deref(), Box::new(f), dead.clone()) { Ok(_s) => { let _ = ready.send(Ok(())); hold(&stop); } Err(e) => { let _ = ready.send(Err(e)); } },
            _ => match computer(Box::new(f), dead.clone()) { Ok(h) => { let _ = ready.send(Ok(())); hold(&stop);
                let (tx, rx) = mpsc::channel::<()>(); unsafe { h.0.stopCaptureWithCompletionHandler(Some(&RcBlock::new(move |_: *mut NSError| { let _ = tx.send(()); }))); } let _ = rx.recv_timeout(Duration::from_secs(2)); }
                Err(e) => { let _ = ready.send(Err(e)); } },
        }
    });
    wait.recv().map_err(|e| e.to_string())??; Ok(j)
}
