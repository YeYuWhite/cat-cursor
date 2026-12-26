use crate::brain::Options;
use std::ptr::null_mut;
use windows_sys::Win32::Media::Audio::{
    PlaySoundW, SND_ASYNC, SND_LOOP, SND_MEMORY, SND_NODEFAULT,
};
const BANK: &[u8] = include_bytes!("../assets/sounds.pcm");
pub struct Sound {
    buf: Vec<u8>,
    pub looping: bool,
    seq: usize,
}
impl Sound {
    pub fn new() -> Self {
        Self {
            buf: vec![],
            looping: false,
            seq: 0,
        }
    }
    pub fn stop(&mut self) {
        unsafe {
            PlaySoundW(std::ptr::null(), null_mut(), 0);
        }
        self.looping = false;
    }
    pub fn cue(&mut self, name: &str, o: Options, pitch: f32) -> bool {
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
            * [1.06, 0.88, 1.04, 1.08, 0.96, 1.02, 0.91, 1.10][o.coat.min(7)]
            * pitch.clamp(0.65, 1.5)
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
        let samples = data.len() / 2;
        let fade = (rate as usize / 200).min(samples / 2).max(1);
        for (i, x) in data.chunks_exact(2).enumerate() {
            let v = i16::from_le_bytes([x[0], x[1]]);
            let envelope =
                (i.min(samples.saturating_sub(i + 1)).min(fade) as f32 / fade as f32).clamp(0., 1.);
            self.buf
                .extend(((v as f32 * o.volume as f32 / 100. * envelope) as i16).to_le_bytes());
        }
        self.looping = matches!(name, "purr" | "rub" | "roll" | "sleep");
        let flags =
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT | if self.looping { SND_LOOP } else { 0 };
        unsafe { PlaySoundW(self.buf.as_ptr().cast(), null_mut(), flags) != 0 }
    }
}
impl Drop for Sound {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_audio_bank_is_complete() {
        let mut pos = 0;
        for _ in 0..14 {
            let n = u32::from_le_bytes(BANK[pos..pos + 4].try_into().unwrap()) as usize;
            assert!(n > 400 && n % 2 == 0);
            pos += 4 + n;
        }
        assert_eq!(pos, BANK.len());
    }
}
