use crate::brain::Options;
use std::ptr::null_mut;
use windows::Win32::{
    Media::Audio::{
        eMultimedia, eRender, Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator,
        MMDeviceEnumerator,
    },
    System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
    },
};
use windows_sys::Win32::Media::Audio::{
    PlaySoundW, SND_ASYNC, SND_LOOP, SND_MEMORY, SND_NODEFAULT,
};
const BANK: &[u8] = include_bytes!("../assets/sounds.pcm");
pub struct Sound {
    buf: Vec<u8>,
    pub looping: bool,
    seq: usize,
    endpoint: Option<IAudioEndpointVolume>,
    initialized: bool,
    last_level: Option<(i32, bool)>,
}
impl Sound {
    pub fn new() -> Self {
        let ok = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        Self {
            buf: vec![],
            looping: false,
            seq: 0,
            endpoint: None,
            initialized: ok,
            last_level: None,
        }
    }
    pub fn stop(&mut self) {
        unsafe {
            PlaySoundW(std::ptr::null(), null_mut(), 0);
        }
        self.looping = false;
    }
    pub fn cue(&mut self, name: &str, o: Options) -> bool {
        self.stop();
        if !o.sound || o.volume == 0 {
            return true;
        }
        let i = match name {
            "drop" => 0,
            "fall" => 1,
            "meow" => 2 + self.seq % 4,
            "mew" => 6 + self.seq % 2,
            "pat" => 8,
            "pats" => 9,
            "purr" => 10,
            "roll" => 11,
            "rub" => 12,
            "sleep" => 13,
            _ => return false,
        };
        self.seq = self.seq.wrapping_add(1);
        let mut pos = 0;
        let mut data = &[][..];
        for k in 0..=i {
            let n = u32::from_le_bytes(BANK[pos..pos + 4].try_into().unwrap()) as usize;
            pos += 4;
            if k == i {
                data = &BANK[pos..pos + n]
            }
            pos += n
        }
        let rate = (22050.
            * [1.06, 0.88, 1.04, 1.08, 0.96][o.coat]
            * (1.0 + ((self.seq % 5) as f32 - 2.) * 0.006)) as u32;
        let n = data.len() as u32;
        self.buf.clear();
        self.buf.reserve(n as usize + 44);
        self.buf.extend(b"RIFF");
        self.buf.extend((n + 36).to_le_bytes());
        self.buf.extend(b"WAVEfmt ");
        self.buf.extend(16u32.to_le_bytes());
        self.buf.extend(1u16.to_le_bytes());
        self.buf.extend(1u16.to_le_bytes());
        self.buf.extend(rate.to_le_bytes());
        self.buf.extend((2 * rate).to_le_bytes());
        self.buf.extend(2u16.to_le_bytes());
        self.buf.extend(16u16.to_le_bytes());
        self.buf.extend(b"data");
        self.buf.extend(n.to_le_bytes());
        for x in data.chunks_exact(2) {
            let v = i16::from_le_bytes([x[0], x[1]]);
            self.buf
                .extend(((v as i32 * o.volume as i32 / 100) as i16).to_le_bytes());
        }
        self.looping = matches!(name, "purr" | "rub" | "roll" | "sleep");
        let flags =
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT | if self.looping { SND_LOOP } else { 0 };
        unsafe { PlaySoundW(self.buf.as_ptr().cast(), null_mut(), flags) != 0 }
    }
    pub fn poll(&mut self) -> bool {
        unsafe {
            if self.endpoint.is_none() {
                self.endpoint = (|| {
                    let e: IMMDeviceEnumerator =
                        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
                    e.GetDefaultAudioEndpoint(eRender, eMultimedia)
                        .ok()?
                        .Activate(CLSCTX_ALL, None)
                        .ok()
                })();
                self.last_level = None;
            }
            let Some(v) = self.endpoint.as_ref() else {
                return false;
            };
            match (v.GetMasterVolumeLevelScalar(), v.GetMute()) {
                (Ok(n), Ok(m)) => {
                    let cur = ((n * 1000.).round() as i32, m.as_bool());
                    self.last_level.replace(cur).is_some_and(|p| p != cur)
                }
                _ => {
                    self.endpoint = None;
                    false
                }
            }
        }
    }
}
impl Drop for Sound {
    fn drop(&mut self) {
        self.stop();
        self.endpoint.take();
        if self.initialized {
            unsafe { CoUninitialize() }
        }
    }
}
