//! Windows: WASAPI process loopback and microphones.
use crate::{Src, SR};
use std::sync::{atomic::{AtomicBool, Ordering::*}, mpsc, Arc};
use windows::core::{implement, Interface, Result, HRESULT};
use windows::Win32::Devices::FunctionDiscovery::{PKEY_Device_EnumeratorName, PKEY_Device_FriendlyName};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::Variant::VT_BLOB;

pub const CONVERT: u32 = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;

pub fn fmt() -> WAVEFORMATEX {
    WAVEFORMATEX { wFormatTag: 3, nChannels: 2, nSamplesPerSec: SR, nAvgBytesPerSec: SR * 8,
        nBlockAlign: 8, wBitsPerSample: 32, cbSize: 0 }
}

pub fn com() { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } }

pub fn device(name: &str) -> Result<IMMDevice> { unsafe {
    let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    if name == "default" { return en.GetDefaultAudioEndpoint(eRender, eConsole); }
    let c = en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
    for i in 0..c.GetCount()? {
        let d = c.Item(i)?;
        let v = d.OpenPropertyStore(STGM_READ)?.GetValue(&PKEY_Device_FriendlyName)?;
        if v.to_string().contains(name) { return Ok(d); }
    }
    panic!("no render device matching {name}");
}}

#[implement(IActivateAudioInterfaceCompletionHandler)]
struct Done(mpsc::Sender<()>);
impl IActivateAudioInterfaceCompletionHandler_Impl for Done_Impl {
    fn ActivateCompleted(&self, _: windows::core::Ref<'_, IActivateAudioInterfaceAsyncOperation>) -> Result<()> {
        let _ = self.0.send(()); Ok(())
    }
}

/// Process loopback client: include or exclude the whole process tree of `pid`.
fn process_client(pid: u32, exclude: bool) -> Result<IAudioClient> { unsafe {
    let mut p = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 { ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
            TargetProcessId: pid,
            ProcessLoopbackMode: if exclude { PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE }
                else { PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE } } } };
    let mut pv = std::mem::ManuallyDrop::new(PROPVARIANT::default());
    let inner = &mut *pv.Anonymous.Anonymous;
    inner.vt = VT_BLOB;
    inner.Anonymous.blob = BLOB { cbSize: std::mem::size_of_val(&p) as u32, pBlobData: &mut p as *mut _ as *mut u8 };
    let (tx, rx) = mpsc::channel();
    let h: IActivateAudioInterfaceCompletionHandler = Done(tx).into();
    let op = ActivateAudioInterfaceAsync(VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, &IAudioClient::IID, Some(&*pv), &h)?;
    rx.recv().unwrap();
    let (mut hr, mut unk) = (HRESULT(0), None);
    op.GetActivateResult(&mut hr, &mut unk)?;
    hr.ok()?;
    unk.unwrap().cast()
}}

/// Picks the capture device and returns it with its display name.
pub fn microphone(want: Option<&str>) -> std::result::Result<(IMMDevice, String), String> { unsafe {
    let f = || -> Result<Vec<(IMMDevice, String, bool)>> {
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let c = en.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        (0..c.GetCount()?).map(|i| {
            let d = c.Item(i)?; let p = d.OpenPropertyStore(STGM_READ)?;
            let bus = p.GetValue(&PKEY_Device_EnumeratorName).map(|v| v.to_string()).unwrap_or_default();
            Ok((d, p.GetValue(&PKEY_Device_FriendlyName)?.to_string(), bus.eq_ignore_ascii_case("USB")))
        }).collect()
    };
    let mut all = f().map_err(|e| e.to_string())?;
    // A virtual cable is not a microphone, unless it is asked for by name.
    match want { Some(w) => all.retain(|d| d.1.contains(w)), None => { all.retain(|d| !d.1.contains("CABLE")); all.sort_by_key(|d| !d.2); } }
    all.into_iter().next().map(|d| (d.0, d.1)).ok_or_else(|| "Chưa thấy micro. Hãy cắm micro USB hoặc USB-C".into())
}}

/// Capture stereo float blocks on a thread until `stop`.
pub fn capture(src: Src, stop: Arc<AtomicBool>, f: impl FnMut(&[f32]) + Send + 'static) -> std::thread::JoinHandle<()> {
    try_capture(src, stop, f).expect("capture failed to start")
}

/// Like `capture`, but reports why it could not start. The thread ends by itself if the device goes away.
pub fn try_capture(src: Src, stop: Arc<AtomicBool>, mut f: impl FnMut(&[f32]) + Send + 'static) -> std::result::Result<std::thread::JoinHandle<()>, String> {
    let (ready, wait) = mpsc::channel();
    let j = std::thread::spawn(move || unsafe {
        com();
        let open = || -> std::result::Result<(IAudioClient, IAudioCaptureClient, windows::Win32::Foundation::HANDLE), String> {
            let e = |e: windows::core::Error| e.to_string();
            let (c, flags): (IAudioClient, u32) = match &src {
                Src::Proc(pid, ex) => (process_client(*pid, *ex).map_err(e)?, AUDCLNT_STREAMFLAGS_LOOPBACK),
                Src::Endpoint(d) => (device(d).map_err(e)?.Activate(CLSCTX_ALL, None).map_err(e)?, AUDCLNT_STREAMFLAGS_LOOPBACK),
                Src::Mic(n) => (microphone(n.as_deref())?.0.Activate(CLSCTX_ALL, None).map_err(e)?, 0),
            };
            c.Initialize(AUDCLNT_SHAREMODE_SHARED, flags | AUDCLNT_STREAMFLAGS_EVENTCALLBACK | CONVERT, 200_000, 0, &fmt(), None).map_err(e)?;
            let ev = CreateEventW(None, false, false, None).map_err(e)?;
            c.SetEventHandle(ev).map_err(e)?;
            let cc: IAudioCaptureClient = c.GetService().map_err(e)?;
            c.Start().map_err(e)?;
            Ok((c, cc, ev))
        };
        let (c, cc, ev) = match open() { Ok(v) => v, Err(e) => { let _ = ready.send(Err(e)); return; } };
        ready.send(Ok(())).unwrap();
        let mut zeros = Vec::new();
        'run: while !stop.load(Relaxed) {
            WaitForSingleObject(ev, 100);
            loop {
                match cc.GetNextPacketSize() { Ok(0) => break, Ok(_) => {}, Err(_) => break 'run }
                let (mut p, mut n, mut fl) = (std::ptr::null_mut(), 0, 0);
                if cc.GetBuffer(&mut p, &mut n, &mut fl, None, None).is_err() { break 'run; }
                let len = n as usize * 2;
                if fl & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 { zeros.resize(len, 0.0); f(&zeros[..len]); }
                else { f(std::slice::from_raw_parts(p as *const f32, len)); }
                let _ = cc.ReleaseBuffer(n);
            }
        }
        let _ = c.Stop();
    });
    wait.recv().map_err(|e| e.to_string())??;
    Ok(j)
}

pub fn session_volume(dev: &str, pid: u32) -> Result<ISimpleAudioVolume> { unsafe {
    let m: IAudioSessionManager2 = device(dev)?.Activate(CLSCTX_ALL, None)?;
    let e = m.GetSessionEnumerator()?;
    for i in 0..e.GetCount()? {
        let s: IAudioSessionControl2 = e.GetSession(i)?.cast()?;
        if s.GetProcessId().unwrap_or(0) == pid { return s.cast(); }
    }
    panic!("no session for pid {pid} on {dev}");
}}
