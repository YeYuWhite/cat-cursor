//! Read-only Core Audio endpoint monitor. Callback is lock-free and never modifies device volume.
use std::{
    ffi::c_void,
    ptr::null_mut,
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use windows::{
    core::{IUnknown, IUnknown_Vtbl, Interface, GUID, HRESULT},
    Win32::{
        Media::Audio::{
            eConsole, eMultimedia, eRender,
            Endpoints::{
                IAudioEndpointVolume, IAudioEndpointVolumeCallback,
                IAudioEndpointVolumeCallback_Vtbl,
            },
            IMMDeviceEnumerator, MMDeviceEnumerator, AUDIO_VOLUME_NOTIFICATION_DATA,
        },
        System::Com::{
            CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
            COINIT_MULTITHREADED,
        },
    },
};
pub const NONE: u32 = u32::MAX;
pub fn pack(v: f32, mute: bool) -> u32 {
    if !v.is_finite() {
        return NONE;
    }
    ((v.clamp(0., 1.) * 1000.).round() as u32) | ((mute as u32) << 16)
}
pub fn unpack(v: u32) -> Option<(f32, bool)> {
    if v == NONE {
        None
    } else {
        Some(((v & 0xffff).min(1000) as f32 / 1000., v & 0x10000 != 0))
    }
}
pub fn changed(a: u32, b: u32) -> bool {
    matches!((unpack(a),unpack(b)),(Some((x,m)),Some((y,n))) if m!=n || (x-y).abs()>0.004)
}
#[repr(C)]
struct Callback {
    vtable: *const IAudioEndpointVolumeCallback_Vtbl,
    refs: AtomicU32,
    value: Arc<AtomicU32>,
}
unsafe extern "system" fn query(p: *mut c_void, i: *const GUID, out: *mut *mut c_void) -> HRESULT {
    if out.is_null() || i.is_null() {
        return HRESULT(0x80004003u32 as i32);
    }
    *out = null_mut();
    if *i == IUnknown::IID || *i == IAudioEndpointVolumeCallback::IID {
        *out = p;
        add(p);
        HRESULT(0)
    } else {
        HRESULT(0x80004002u32 as i32)
    }
}
unsafe extern "system" fn add(p: *mut c_void) -> u32 {
    (*(p as *mut Callback)).refs.fetch_add(1, Ordering::Relaxed) + 1
}
unsafe extern "system" fn release(p: *mut c_void) -> u32 {
    let n = (*(p as *mut Callback)).refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if n == 0 {
        drop(Box::from_raw(p as *mut Callback))
    }
    n
}
unsafe extern "system" fn notify(
    p: *mut c_void,
    d: *mut AUDIO_VOLUME_NOTIFICATION_DATA,
) -> HRESULT {
    if !d.is_null() {
        let d = &*d;
        (*(p as *mut Callback))
            .value
            .store(pack(d.fMasterVolume, d.bMuted.as_bool()), Ordering::Release);
    }
    HRESULT(0)
}
static VTABLE: IAudioEndpointVolumeCallback_Vtbl = IAudioEndpointVolumeCallback_Vtbl {
    base__: IUnknown_Vtbl {
        QueryInterface: query,
        AddRef: add,
        Release: release,
    },
    OnNotify: notify,
};
fn callback() -> (IAudioEndpointVolumeCallback, Arc<AtomicU32>) {
    let value = Arc::new(AtomicU32::new(NONE));
    let p = Box::into_raw(Box::new(Callback {
        vtable: &VTABLE,
        refs: AtomicU32::new(1),
        value: value.clone(),
    }));
    (
        unsafe { IAudioEndpointVolumeCallback::from_raw(p.cast()) },
        value,
    )
}
struct Device {
    id: String,
    endpoint: IAudioEndpointVolume,
    callback: IAudioEndpointVolumeCallback,
    value: Arc<AtomicU32>,
    registered: bool,
    last: u32,
    last_poll: Instant,
    failed: bool,
}
impl Drop for Device {
    fn drop(&mut self) {
        if self.registered {
            unsafe {
                let _ = self.endpoint.UnregisterControlChangeNotify(&self.callback);
            }
        }
    }
}
pub struct Monitor {
    com: bool,
    enumerator: Option<IMMDeviceEnumerator>,
    devices: Vec<Device>,
    refresh: Option<Instant>,
}
impl Monitor {
    pub fn new() -> Self {
        let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        Self {
            com,
            enumerator: None,
            devices: vec![],
            refresh: None,
        }
    }
    pub fn stop(&mut self) {
        self.devices.clear();
        self.enumerator = None;
        self.refresh = None;
    }
    pub fn health(&self) -> (usize, usize, usize) {
        (
            self.devices.len(),
            self.devices.iter().filter(|d| d.registered).count(),
            self.devices.iter().filter(|d| d.last != NONE).count(),
        )
    }
    pub fn poll(&mut self) -> Option<u32> {
        if !self.com {
            return None;
        }
        let now = Instant::now();
        if self
            .refresh
            .is_none_or(|t| now - t >= Duration::from_secs(2))
        {
            self.refresh = Some(now);
            unsafe {
                if self.enumerator.is_none() {
                    self.enumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok();
                }
                let Some(en) = &self.enumerator else {
                    return None;
                };
                let mut ids = vec![];
                for role in [eConsole, eMultimedia] {
                    let Ok(dev) = en.GetDefaultAudioEndpoint(eRender, role) else {
                        continue;
                    };
                    let Ok(raw) = dev.GetId() else { continue };
                    let id = raw.to_string().unwrap_or_default();
                    CoTaskMemFree(Some(raw.0.cast()));
                    if id.is_empty() || ids.contains(&id) {
                        continue;
                    }
                    ids.push(id.clone());
                    if self.devices.iter().any(|d| d.id == id) {
                        continue;
                    }
                    let Ok(endpoint) = dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)
                    else {
                        continue;
                    };
                    let (cb, value) = callback();
                    let last = match (endpoint.GetMasterVolumeLevelScalar(), endpoint.GetMute()) {
                        (Ok(v), Ok(m)) => pack(v, m.as_bool()),
                        _ => NONE,
                    };
                    let registered = endpoint.RegisterControlChangeNotify(&cb).is_ok();
                    self.devices.push(Device {
                        id,
                        endpoint,
                        callback: cb,
                        value,
                        registered,
                        last,
                        last_poll: now,
                        failed: false,
                    });
                }
                self.devices.retain(|d| ids.contains(&d.id));
            }
        }
        let mut changed_value = None;
        for d in &mut self.devices {
            let mut v = d.value.swap(NONE, Ordering::AcqRel);
            // Callback is primary. Poll at 250 ms if unavailable, or every 2s as a fail-safe.
            if v == NONE
                && now - d.last_poll >= Duration::from_millis(if d.registered { 2000 } else { 250 })
            {
                d.last_poll = now;
                unsafe {
                    if let (Ok(x), Ok(m)) = (
                        d.endpoint.GetMasterVolumeLevelScalar(),
                        d.endpoint.GetMute(),
                    ) {
                        v = pack(x, m.as_bool())
                    } else {
                        self.refresh = None;
                        d.failed = true;
                    }
                }
            }
            if v != NONE {
                if changed(d.last, v) {
                    changed_value = Some(v)
                }
                if changed(d.last, v) || d.last == NONE {
                    d.last = v;
                }
            }
        }
        self.devices.retain(|d| !d.failed);
        changed_value
    }
}
impl Drop for Monitor {
    fn drop(&mut self) {
        self.stop();
        if self.com {
            unsafe { CoUninitialize() }
        }
    }
}
pub fn probe() -> (usize, usize, usize, bool) {
    let mut m = Monitor::new();
    let _ = m.poll();
    let (devices, registered, readable) = m.health();
    let (cb, v) = callback();
    let mut d: AUDIO_VOLUME_NOTIFICATION_DATA = unsafe { std::mem::zeroed() };
    d.fMasterVolume = 0.73;
    let ok =
        unsafe { cb.OnNotify(&mut d) }.is_ok() && v.load(Ordering::Acquire) == pack(0.73, false);
    (devices, registered, readable, ok)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notification_value() {
        let (cb, v) = callback();
        let mut data: AUDIO_VOLUME_NOTIFICATION_DATA = unsafe { std::mem::zeroed() };
        data.fMasterVolume = 0.72;
        assert!(unsafe { cb.OnNotify(&mut data) }.is_ok());
        assert!(changed(pack(0.5, false), v.load(Ordering::Acquire)));
        assert!(!changed(NONE, pack(0.7, false)));
        assert!(changed(pack(0.7, false), pack(0.7, true)));
    }
}
