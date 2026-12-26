use crate::rig::*;
use std::f32::consts::PI;
#[derive(Clone, Copy)]
pub struct Options {
    pub enabled: bool,
    pub coat: usize,
    pub size: f32,
    pub companion: bool,
    pub dot: u8,
    pub sound: bool,
    pub volume: u8,
    pub scroll: bool,
    pub shake: bool,
    pub nap: bool,
    pub vol_react: bool,
    pub bones: bool,
    pub hotkey: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            enabled: true,
            coat: 0,
            size: 1.,
            companion: false,
            dot: 1,
            sound: true,
            volume: 65,
            scroll: true,
            shake: true,
            nap: true,
            vol_react: true,
            bones: false,
            hotkey: false,
        }
    }
}
impl Options {
    fn path() -> Option<std::path::PathBuf> {
        Some(
            std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
                .join("CatCursorRust/settings.ini"),
        )
    }
    pub fn load() -> Self {
        let mut o = Self::default();
        if let Some(s) = Self::path().and_then(|p| std::fs::read_to_string(p).ok()) {
            for line in s.lines() {
                if let Some((k, v)) = line.split_once('=') {
                    let b = v == "true";
                    match k {
                        "enabled" => o.enabled = b,
                        "coat" => o.coat = v.parse::<usize>().unwrap_or(0).min(4),
                        "size" => {
                            o.size = v
                                .parse::<f32>()
                                .ok()
                                .filter(|x| x.is_finite())
                                .unwrap_or(1.)
                                .clamp(0.6, 1.6)
                        }
                        "companion" => o.companion = b,
                        "dot" => o.dot = v.parse::<u8>().unwrap_or(1).min(2),
                        "sound" => o.sound = b,
                        "volume" => o.volume = v.parse::<u8>().unwrap_or(65).min(100),
                        "scroll" => o.scroll = b,
                        "shake" => o.shake = b,
                        "nap" => o.nap = b,
                        "volume_reaction" => o.vol_react = b,
                        "bones" => o.bones = b,
                        "hotkey" => o.hotkey = b,
                        _ => (),
                    }
                }
            }
        }
        o
    }
    pub fn save(&self) {
        if let Some(p) = Self::path() {
            let _ = std::fs::create_dir_all(p.parent().unwrap());
            let _=std::fs::write(p,format!("enabled={}\ncoat={}\nsize={}\ncompanion={}\ndot={}\nsound={}\nvolume={}\nscroll={}\nshake={}\nnap={}\nvolume_reaction={}\nbones={}\nhotkey={}\n",self.enabled,self.coat,self.size,self.companion,self.dot,self.sound,self.volume,self.scroll,self.shake,self.nap,self.vol_react,self.bones,self.hotkey));
        }
    }
}
#[derive(Clone)]
pub struct Brain {
    pub x: f32,
    pub y: f32,
    pub yaw: f32,
    pub clip: usize,
    pub t: f32,
    pub idle: f32,
    pub pose: Pose,
    from: Pose,
    mix: f32,
    lock: f32,
    px: f32,
    py: f32,
    anchor: (f32, f32),
    last_dx: f32,
    last_dy: f32,
    shakes: f32,
    travel: f32,
    roll: f32,
    press: Option<(f32, f32)>,
    drag: bool,
    pending: Option<usize>,
    tease: f32,
    teased: bool,
    pub speed: f32,
    pub audio: Option<&'static str>,
}
impl Brain {
    pub fn new(x: f32, y: f32) -> Self {
        let p = pose(0, 0., REST);
        Self {
            x,
            y,
            yaw: REST,
            clip: 0,
            t: 0.,
            idle: 0.,
            pose: p,
            from: p,
            mix: 1.,
            lock: 0.,
            px: x,
            py: y,
            anchor: (x, y),
            last_dx: 0.,
            last_dy: 0.,
            shakes: 0.,
            travel: 0.,
            roll: 0.,
            press: None,
            drag: false,
            pending: None,
            tease: 0.,
            teased: false,
            speed: 0.,
            audio: None,
        }
    }
    fn change(&mut self, c: usize) {
        if self.clip != c {
            self.from = self.pose;
            self.mix = 0.;
            self.clip = c;
            self.t = 0.;
        }
    }
    pub fn force(&mut self, c: usize) {
        self.change(c);
        self.t = 0.;
        self.lock = DUR[c];
        self.idle = 0.;
        self.audio = match c {
            8 | 9 => Some("pat"),
            10 => Some("pats"),
            11 => Some("rub"),
            12 => Some("fall"),
            13 => Some("purr"),
            15 => Some("meow"),
            16 => Some("roll"),
            6 => Some("sleep"),
            7 => Some("mew"),
            _ => None,
        };
    }
    pub fn click(&mut self, c: usize, x: f32, y: f32) {
        if c == 8 {
            self.press = Some((x, y));
        }
        self.idle = 0.;
        self.tease = 0.;
        if (self.x - x).hypot(self.y - y) > 44. {
            self.pending = Some(c);
            self.lock = 0.;
            self.change(2)
        } else {
            self.force(c)
        }
    }
    pub fn release(&mut self) {
        self.press = None;
        if self.drag {
            self.drag = false;
            self.lock = 0.;
            self.audio = Some("drop")
        }
    }
    pub fn wheel(&mut self, d: i16) {
        self.roll = (self.roll + (d as f32 / 120.).abs() * 2.9).clamp(0., 11.);
        if self.clip != 16 {
            self.force(16)
        }
        self.lock = 0.15;
    }
    pub fn update(&mut self, dt: f32, x: f32, y: f32, o: Options) {
        let dt = dt.clamp(0.001, 0.12);
        let (dx, dy) = (x - self.px, y - self.py);
        let distance = dx.hypot(dy);
        self.px = x;
        self.py = y;
        self.speed += (distance / dt - self.speed) * (1. - (-dt * 12.).exp());
        self.lock = (self.lock - dt).max(0.);
        self.shakes *= (-dt * 4.).exp();
        self.travel = self.travel * (-dt * 5.).exp() + distance;
        self.tease = (self.tease - dt).max(0.);
        if distance > 0.8 {
            if dx * self.last_dx + dy * self.last_dy < -6. {
                self.shakes += 1.;
            }
            self.last_dx = dx;
            self.last_dy = dy;
        }
        let sleep = self.clip == 5 || self.clip == 6;
        if (x - self.anchor.0).hypot(y - self.anchor.1) > if sleep { 8.5 } else { 2. } {
            self.idle = 0.;
            self.anchor = (x, y);
            if sleep {
                self.force(7)
            }
        } else {
            self.idle += dt
        }
        if let Some((ax, ay)) = self.press {
            if !self.drag && (x - ax).hypot(y - ay) > 6. {
                self.drag = true;
                self.pending = None;
                self.force(11)
            }
        }
        if o.shake && self.lock == 0. && self.shakes > 2.45 {
            if self.travel > 95. {
                self.force(12)
            } else if self.travel > 31. {
                self.tease = 0.45;
                self.teased = true;
                self.change(3)
            } else {
                self.force(13)
            }
            self.shakes = 0.;
        }
        let (tx, ty) = (
            x + if o.companion { 28. } else { 0. },
            y + if o.companion { 22. } else { 0. },
        );
        let (cx, cy) = (tx - self.x, ty - self.y);
        let far = cx.hypot(cy);
        let gain = if self.pending.is_some() || self.teased && self.tease == 0. {
            24.
        } else {
            13.
        };
        if self.tease == 0. {
            let a = 1. - (-dt * gain).exp();
            self.x += cx * a;
            self.y += cy * a;
            if far < 3. {
                self.teased = false
            }
        }
        let dir = if far > 2. && self.idle < 0.7 {
            cx.atan2(cy)
        } else {
            REST
        };
        let da = (dir - self.yaw + PI).rem_euclid(2. * PI) - PI;
        self.yaw += da * (1. - (-dt * 9.).exp());
        if let Some(c) = self.pending {
            if far < 13. {
                self.pending = None;
                self.force(c)
            }
        }
        if self.roll > 0. {
            self.roll *= (-dt * 3.1).exp();
            if self.roll < 0.12 {
                self.roll = 0.;
                self.lock = 0.
            }
        }
        if self.drag {
            self.change(11)
        } else if self.roll > 0. {
            self.change(16)
        } else if self.lock == 0. && self.tease == 0. {
            let c = if o.nap && self.idle >= 5.1 {
                6
            } else if o.nap && self.idle >= 3.6 {
                5
            } else if self.idle >= 1. {
                3
            } else if far > 18. || self.speed > if self.clip == 2 { 225. } else { 320. } {
                2
            } else if far > 2. || self.speed > 24. {
                1
            } else {
                0
            };
            if c != self.clip {
                if c == 6 {
                    self.audio = Some("sleep")
                }
                self.change(c);
                if c == 5 {
                    self.t = 0.36 * DUR[5]
                }
            }
        }
        self.t += dt
            * if self.clip == 16 {
                self.roll.clamp(0.45, 3.)
            } else {
                1.
            };
        let q = if matches!(self.clip, 5 | 7 | 8 | 9 | 10 | 12 | 13 | 15) {
            (self.t / DUR[self.clip]).min(1.)
        } else {
            (self.t / DUR[self.clip]).fract()
        };
        let mut target = pose(self.clip, q, self.yaw);
        if self.clip == 3 && self.idle > 2.35 {
            target[49] *= 1. - 0.65 * smooth(2.35, 2.75, self.idle)
        }
        if self.tease > 0. {
            target[19] += da.clamp(-0.75, 0.75)
        }
        if self.clip == 1 || self.clip == 2 {
            target[5] += da.clamp(-1., 1.) * 0.12
        }
        self.mix = (self.mix + dt / 0.12).min(1.);
        self.pose = blend(&self.from, &target, smooth(0., 1., self.mix));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nap_bump_wake() {
        let mut b = Brain::new(0., 0.);
        for _ in 0..400 {
            b.update(0.016, 0., 0., Options::default())
        }
        assert_eq!(b.clip, 6);
        b.update(0.016, 4., 0., Options::default());
        assert_eq!(b.clip, 6);
        b.update(0.016, 14., 0., Options::default());
        assert_eq!(b.clip, 7)
    }
    #[test]
    fn clicks_drag_release() {
        let mut b = Brain::new(0., 0.);
        b.click(8, 0., 0.);
        assert_eq!(b.clip, 8);
        b.update(0.02, 10., 0., Options::default());
        assert_eq!(b.clip, 11);
        b.release();
        assert_eq!(b.audio, Some("drop"));
    }
    #[test]
    fn chase_roll() {
        let mut b = Brain::new(0., 0.);
        b.click(9, 150., 0.);
        for _ in 0..10 {
            b.update(0.02, 150., 0., Options::default())
        }
        assert_eq!(b.clip, 9);
        b.release();
        b.wheel(120);
        b.update(0.02, 150., 0., Options::default());
        assert_eq!(b.clip, 16)
    }
}
