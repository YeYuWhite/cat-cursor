use crate::{
    dock::{Dock, Target, WorkArea},
    gesture::{Gesture, Motion},
    rig::*,
};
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
    pub fps: u32,
    pub above_menus: bool,
    pub soft: bool,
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
            fps: 0,
            above_menus: true,
            soft: true,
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
        Self::path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|s| Self::parse(&s))
            .unwrap_or_default()
    }
    fn parse(s: &str) -> Self {
        let mut o = Self::default();
        for line in s.lines() {
            if let Some((key, value)) = line.split_once('=') {
                let k = key.trim();
                let v = value.trim();
                let b = if v.eq_ignore_ascii_case("true") {
                    Some(true)
                } else if v.eq_ignore_ascii_case("false") {
                    Some(false)
                } else {
                    None
                };
                match k {
                    "enabled" => o.enabled = b.unwrap_or(o.enabled),
                    "coat" => {
                        if let Ok(v) = v.parse::<usize>() {
                            o.coat = v.min(COAT_COUNT - 1)
                        }
                    }
                    "size" => {
                        if let Ok(n) = v.parse::<f32>() {
                            if n.is_finite() {
                                o.size = n.clamp(0.6, 1.6);
                            }
                        }
                    }
                    "companion" => o.companion = b.unwrap_or(o.companion),
                    "dot" => {
                        if let Ok(n) = v.parse::<u8>() {
                            o.dot = n.min(2)
                        }
                    }
                    "sound" => o.sound = b.unwrap_or(o.sound),
                    "volume" => {
                        if let Ok(n) = v.parse::<u8>() {
                            o.volume = n.min(100)
                        }
                    }
                    "scroll" => o.scroll = b.unwrap_or(o.scroll),
                    "shake" => o.shake = b.unwrap_or(o.shake),
                    "nap" => o.nap = b.unwrap_or(o.nap),
                    "volume_reaction" => o.vol_react = b.unwrap_or(o.vol_react),
                    "bones" => o.bones = b.unwrap_or(o.bones),
                    "hotkey" => o.hotkey = b.unwrap_or(o.hotkey),
                    "above_menus" => o.above_menus = b.unwrap_or(o.above_menus),
                    "soft" => o.soft = b.unwrap_or(o.soft),
                    "fps" => {
                        if let Ok(n) = v.parse::<u32>() {
                            if n == 0 || (30..=300).contains(&n) {
                                o.fps = n
                            }
                        }
                    }
                    _ => (),
                }
            }
        }
        o
    }
    pub fn restore_interactions(&mut self) {
        self.sound = true;
        self.vol_react = true;
        self.shake = true;
        self.scroll = true;
        self.nap = true;
        if self.volume == 0 {
            self.volume = 65;
        }
    }
    pub fn active_interactions(&self) -> usize {
        [
            self.sound,
            self.vol_react,
            self.shake,
            self.scroll,
            self.nap,
        ]
        .into_iter()
        .filter(|v| *v)
        .count()
    }
    fn serialize(&self) -> String {
        format!("enabled={}\ncoat={}\nsize={}\ncompanion={}\ndot={}\nsound={}\nvolume={}\nscroll={}\nshake={}\nnap={}\nvolume_reaction={}\nbones={}\nhotkey={}\nfps={}\nabove_menus={}\nsoft={}\n",self.enabled,self.coat,self.size,self.companion,self.dot,self.sound,self.volume,self.scroll,self.shake,self.nap,self.vol_react,self.bones,self.hotkey,self.fps,self.above_menus,self.soft)
    }
    pub fn save(&self) {
        if let Some(p) = Self::path() {
            let Some(dir) = p.parent() else { return };
            if std::fs::create_dir_all(dir).is_err() {
                return;
            }
            let temp = dir.join(format!("settings-{}.tmp", std::process::id()));
            if std::fs::write(&temp, self.serialize()).is_ok() {
                if std::fs::rename(&temp, &p).is_err() {
                    let _ = std::fs::remove_file(&temp);
                }
            }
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
    dock: Dock,
    motion: Motion,
    feet: crate::feet::Planner,
    pub dpi_scale: f32,
    chase_speed: f32,
    yaw_velocity: f32,
    run_hold: f32,
    running: bool,
    fascinated: bool,
    still: f32,
    pounce: bool,
    turn_bank: f32,
    volume_cooldown: f32,
    meow_yaw: f32,
    pub audio_pitch: f32,
    roll: f32,
    roll_angle: f32,
    roll_velocity: f32,
    scroll_idle: f32,
    roll_stage: u8,
    roll_curl: f32,
    press: Option<(f32, f32)>,
    drag: bool,
    pending: Option<usize>,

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
            dock: Dock::default(),
            motion: Motion::default(),
            feet: crate::feet::Planner::default(),
            dpi_scale: 1.,
            chase_speed: 0.,
            yaw_velocity: 0.,
            run_hold: 0.,
            running: false,
            fascinated: false,
            still: 0.,
            pounce: false,
            turn_bank: 0.,
            volume_cooldown: 0.,
            meow_yaw: REST,
            audio_pitch: 1.,
            roll: 0.,
            roll_angle: 0.,
            roll_velocity: 0.,
            scroll_idle: 0.,
            roll_stage: 0,
            roll_curl: 0.,
            press: None,
            drag: false,
            pending: None,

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
        if c != 16 {
            self.roll = 0.;
            self.roll_stage = 0;
            self.roll_velocity = 0.;
            self.roll_curl = 0.;
        }
        if self.clip == c {
            self.from = self.pose;
            self.mix = 0.;
        }
        self.change(c);
        self.t = 0.;
        self.audio_pitch = 1.;
        if c == 15 {
            self.meow_yaw = if self.yaw.abs() > 1.7 {
                if self.yaw >= 0. {
                    0.45
                } else {
                    -0.45
                }
            } else {
                self.yaw
            };
        }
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
        self.fascinated = false;
        self.pounce = false;
        self.motion.reset();
        if (self.x - x).hypot(self.y - y) > 44. {
            self.pending = Some(c);
            self.lock = 0.;
            self.change(2)
        } else {
            self.force(c)
        }
    }
    pub fn volume(&mut self, v: f32, muted: bool) {
        if self.volume_cooldown > 0. {
            return;
        }
        self.volume_cooldown = 0.36;
        self.pending = None;
        self.roll = 0.;
        self.roll_stage = 0;
        self.roll_velocity = 0.;
        self.roll_curl = 0.;
        self.fascinated = false;
        self.pounce = false;
        self.motion.reset();
        self.force(15);
        self.audio_pitch = if muted {
            0.76
        } else {
            0.82 + 0.46 * v.clamp(0., 1.)
        };
    }
    pub fn is_fascinated(&self) -> bool {
        self.fascinated
    }
    pub fn reset_motion_at(&mut self, x: f32, y: f32) {
        self.px = x;
        self.py = y;
        self.anchor = (x, y);
        self.motion.reset();
        self.dock.reset();
        self.idle = 0.;
    }
    pub fn set_companion_area(&mut self, bounds: Option<[f32; 4]>) {
        self.dock.area = bounds.and_then(WorkArea::from_bounds);
    }
    pub fn companion_target(&self) -> Option<Target> {
        self.dock.last
    }
    pub fn companion_body(&self, size: f32) -> (f32, f32) {
        Dock::body_origin(
            (self.x, self.y),
            self.yaw,
            (46. / 60.) * size * self.dpi_scale.max(0.75),
        )
    }
    pub fn is_pressing(&self) -> bool {
        self.press.is_some()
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
        if d == 0 {
            return;
        }
        self.fascinated = false;
        self.pounce = false;
        self.pending = None;
        self.scroll_idle = 0.;
        self.roll_velocity = (self.roll_velocity + d as f32 / 120. * 10.).clamp(-25., 25.);
        if self.roll_stage == 0 {
            self.roll_angle = 0.;
            self.roll_curl = 0.;
            self.force(16);
        }
        self.roll_stage = 1;
        self.roll = 1.;
        self.lock = 0.15;
        self.audio_pitch = 1.;
    }
    pub fn update(&mut self, dt: f32, x: f32, y: f32, o: Options) {
        let dt = dt.clamp(0.001, 0.12);
        let (dx, dy) = (x - self.px, y - self.py);
        let distance = dx.hypot(dy);
        self.px = x;
        self.py = y;
        let unit = self.dpi_scale.max(0.75);
        let raw_speed = distance / dt / unit;
        let rate = if raw_speed > self.speed { 22. } else { 8.5 };
        self.speed += (raw_speed - self.speed) * (1. - (-dt * rate).exp());
        if self.speed < 2. {
            self.speed = 0.;
        }
        self.lock = (self.lock - dt).max(0.);
        self.run_hold = (self.run_hold - dt).max(0.);
        self.volume_cooldown = (self.volume_cooldown - dt).max(0.);
        let sleep = self.clip == 5 || self.clip == 6;
        if (x - self.anchor.0).hypot(y - self.anchor.1) / unit > if sleep { 8.5 } else { 2. } {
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
        if self.fascinated {
            self.still = if raw_speed < 48. { self.still + dt } else { 0. };
            if self.still >= 0.085 || (self.x - x).hypot(self.y - y) > 360. * unit {
                self.fascinated = false;
                self.pounce = (self.x - x).hypot(self.y - y) > 24. * unit;
                self.motion.reset();
                self.run_hold = 0.28;
            }
        }
        let locked = matches!(self.clip, 12 | 13) && self.lock > 0.;
        let gesture = self.motion.advance(
            dt,
            x / unit,
            y / unit,
            o.shake && !self.drag && self.roll == 0.,
            self.fascinated,
            locked,
        );
        match gesture {
            Gesture::Spin => {
                self.fascinated = false;
                self.pounce = false;
                self.pending = None;
                self.roll = 0.;
                self.force(12);
            }
            Gesture::Purr => {
                self.fascinated = false;
                self.pounce = false;
                self.pending = None;
                self.force(13);
            }
            Gesture::Tease if self.lock == 0. => {
                self.fascinated = true;
                self.still = 0.;
                self.pounce = false;
                self.running = false;
                self.idle = 0.;
                self.change(0);
            }
            _ => (),
        }
        let dock = if o.companion {
            Some(self.dock.update(
                dt,
                (x, y),
                (dx, dy),
                (self.x, self.y),
                self.yaw,
                o.size,
                unit,
                self.idle > 0.6 && raw_speed < 12.,
                self.press.is_some() || self.drag || self.fascinated || self.lock > 0.,
            ))
        } else {
            if self.dock.slot.is_some() {
                self.dock.reset();
            }
            None
        };
        let (mut tx, mut ty) = dock.map(|d| d.hotspot).unwrap_or((x, y));
        // A settled cat ignores subpixel movements, rather than sliding in its sit pose.
        if o.companion
            && self.clip == 3
            && self.idle > 0.65
            && (tx - self.x).hypot(ty - self.y) < 2.1 * unit
            && self.lock == 0.
        {
            tx = self.x;
            ty = self.y;
        }
        let (cx, cy) = (tx - self.x, ty - self.y);
        let far = cx.hypot(cy);
        let dist = far / unit;
        if self.pounce || self.pending.is_some() || self.speed >= 340. || dist >= 48. {
            self.running = true;
            self.run_hold = 0.22;
        } else if self.running && self.speed < 185. && dist < 18. && self.run_hold == 0. {
            self.running = false
        }
        let asleep = matches!(self.clip, 5 | 6) && self.idle > 0.;
        let reaction_pinned = self.lock > 0. && matches!(self.clip, 8 | 9 | 10 | 11);
        let frozen =
            self.fascinated || asleep || self.lock > 0. && matches!(self.clip, 12 | 13 | 7);
        if !frozen {
            if far < 0.35 {
                self.x = tx;
                self.y = ty;
                self.chase_speed = 0.;
                self.pounce = false;
            } else if self.drag || reaction_pinned {
                let a = 1. - (-42. * dt).exp();
                self.x += cx * a;
                self.y += cy * a;
                self.chase_speed = 0.;
            } else {
                let cap = if self.pounce || self.pending.is_some() {
                    1080.
                } else if self.running {
                    (520. + dist * 2.2).clamp(680., 980.)
                } else {
                    (150. + dist * 4.5).clamp(230., 370.)
                } * unit;
                let desired = cap.min(
                    far * if self.running || self.pounce {
                        11.5
                    } else {
                        10.5
                    },
                );
                let g = if desired > self.chase_speed { 18. } else { 22. };
                self.chase_speed += (desired - self.chase_speed) * (1. - (-g * dt).exp());
                let step = far.min(self.chase_speed * dt);
                self.x += cx / far * step;
                self.y += cy / far * step;
                if dist - step / unit < 12. {
                    self.pounce = false;
                }
            }
        } else {
            self.chase_speed *= (-22. * dt).exp();
        }
        let dir = if self.fascinated {
            if self.yaw > 0. {
                0.35
            } else {
                -0.35
            }
        } else if self.lock > 0. && self.clip == 15 {
            self.meow_yaw
        } else if self.lock > 0. && matches!(self.clip, 12 | 13 | 7) {
            self.yaw
        } else if dist > 2. && (self.idle < 0.7 || o.companion && dist > 8.) {
            cx.atan2(cy)
        } else if let Some(d) = dock {
            d.yaw
        } else {
            REST
        };
        // Critically damped turn with bounded angular velocity; substep when idle rate is low.
        let sub = (dt / 0.012).ceil() as usize;
        for _ in 0..sub {
            let d = (dir - self.yaw + PI).rem_euclid(2. * PI) - PI;
            let h = dt / sub as f32;
            let k = if self.fascinated { 9. } else { 21. };
            self.yaw_velocity += (k * k * d - 2. * k * self.yaw_velocity) * h;
            self.yaw_velocity = self.yaw_velocity.clamp(-17., 17.);
            self.yaw = (self.yaw + self.yaw_velocity * h + PI).rem_euclid(2. * PI) - PI;
        }
        self.turn_bank += ((-self.yaw_velocity * 0.024).clamp(-0.2, 0.2) - self.turn_bank)
            * (1. - (-13. * dt).exp());
        if let Some(c) = self.pending {
            if (tx - self.x).hypot(ty - self.y) < 13. * unit {
                self.pending = None;
                self.force(c);
            }
        }
        if self.roll_stage != 0 {
            self.scroll_idle += dt;
            match self.roll_stage {
                1 => {
                    self.roll_curl += (1. - self.roll_curl) * (1. - (-dt * 20.).exp());
                    self.roll_angle += self.roll_velocity * dt;
                    if self.scroll_idle > 0.075 {
                        self.roll_velocity *= (-dt * 5.5).exp();
                    }
                    if self.scroll_idle > 0.13 && self.roll_velocity.abs() < 1.8 {
                        self.roll_stage = 2;
                    }
                }
                2 => {
                    let target = (self.roll_angle / (2. * PI)).round() * (2. * PI);
                    let error = target - self.roll_angle;
                    self.roll_velocity += (95. * error - 19.5 * self.roll_velocity) * dt;
                    self.roll_angle += self.roll_velocity * dt;
                    if error.abs() < 0.05 && self.roll_velocity.abs() < 0.15 {
                        self.roll_stage = 3;
                        self.roll_velocity = 0.;
                    }
                }
                _ => {
                    self.roll_curl = (self.roll_curl - dt / 0.32).max(0.);
                    if self.roll_curl <= 0.01 {
                        self.roll_stage = 0;
                        self.roll = 0.;
                        self.lock = 0.;
                    }
                }
            }
        }
        if self.drag {
            self.change(11)
        } else if self.roll > 0. {
            self.change(16)
        } else if self.lock == 0. && !self.fascinated {
            let settled = !o.companion || dist < 7. && self.chase_speed / unit < 32.;
            let c = if o.nap && self.idle >= 5.1 && settled {
                6
            } else if o.nap && self.idle >= 3.6 && settled {
                5
            } else if self.idle >= 1. && settled {
                3
            } else if self.running && (dist > 3. || self.speed > 24.) {
                2
            } else if dist > 2. || self.speed > 24. {
                1
            } else {
                0
            };
            if c != self.clip {
                if c == 6 {
                    self.audio_pitch = 1.;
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
                1.
            } else if self.clip == 1 {
                (self.speed.max(self.chase_speed / unit) / 210.).clamp(0.75, 1.55)
            } else if self.clip == 2 {
                (self.speed.max(self.chase_speed / unit) / 520.).clamp(1.1, 2.15)
            } else {
                1.
            };
        let q = if self.clip == 16 && self.roll_stage != 0 {
            (self.roll_angle / (2. * PI)).rem_euclid(1.)
        } else if matches!(self.clip, 5 | 7 | 8 | 9 | 10 | 12 | 13 | 15) {
            (self.t / DUR[self.clip]).min(1.)
        } else {
            (self.t / DUR[self.clip]).fract()
        };
        let mut target = pose(self.clip, q, self.yaw);
        if self.clip == 16 && self.roll_stage != 0 {
            target = blend(
                &pose(0, self.t.fract(), self.yaw),
                &target,
                smooth(0., 1., self.roll_curl),
            );
        }
        if self.clip == 3 && self.idle > 2.35 {
            target[49] *= 1. - 0.65 * smooth(2.35, 2.75, self.idle)
        }
        if self.fascinated {
            let gaze = (cx.atan2(cy) - self.yaw + PI).rem_euclid(2. * PI) - PI;
            target[19] += gaze.clamp(-0.78, 0.78);
            target[50] += gaze.clamp(-1., 1.) * 0.4;
        }
        if self.clip == 1 || self.clip == 2 {
            target[5] += self.turn_bank;
        }
        let blend_time = if matches!(self.clip, 8 | 9 | 10 | 15) {
            0.075
        } else if self.pounce {
            0.05
        } else if matches!(self.clip, 5 | 6) {
            0.22
        } else {
            0.12
        };
        self.mix = (self.mix + dt / blend_time).min(1.);
        let u = self.mix;
        self.pose = blend(&self.from, &target, u * u * u * (10. + u * (-15. + 6. * u)));
        let scale = (46. / 60.) * o.size * unit;
        let anchor = project(V(0., 0., 41.8).yaw(self.yaw));
        let ground = (
            self.x / scale - anchor.0,
            (self.y / scale - anchor.1) / 0.3746066,
        );
        self.feet.apply(
            &mut self.pose,
            dt,
            ground,
            self.yaw,
            self.yaw_velocity,
            self.clip,
            self.clip <= 4 && self.lock == 0. && !self.drag && self.roll == 0.,
            dist > 4.2 || self.pounce,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_spin_purr_actions() {
        for hz in [60., 165., 300.] {
            for (amp, freq, clip, cue) in [(28., 7., 13, "purr"), (100., 10., 12, "fall")] {
                let mut b = Brain::new(0., 0.);
                let mut hit = false;
                for n in 0..(hz * 1.1) as usize {
                    let t = n as f32 / hz;
                    let x = (t * freq * std::f32::consts::TAU).sin() * amp;
                    b.update(1. / hz, x, 0., Options::default());
                    if b.clip == clip {
                        assert_eq!(b.audio, Some(cue));
                        hit = true;
                        break;
                    }
                }
                assert!(hit, "{hz}/{clip}");
            }
        }
    }
    #[test]
    fn tease_stops_then_pounces() {
        let mut b = Brain::new(0., 0.);
        let mut seen = false;
        for n in 0..110 {
            let t = n as f32 / 165.;
            b.update(
                1. / 165.,
                (t * 2.8 * std::f32::consts::TAU).sin() * 65.,
                0.,
                Options::default(),
            );
            if b.fascinated {
                seen = true;
                break;
            }
        }
        assert!(seen);
        let x = b.px;
        let mut left = false;
        for _ in 0..30 {
            b.update(1. / 165., x, 0., Options::default());
            if !b.fascinated {
                left = true;
                break;
            }
        }
        assert!(left);
    }
    #[test]
    fn volume_meows_with_pitch_and_cooldown() {
        let mut b = Brain::new(0., 0.);
        b.volume(0.8, false);
        assert_eq!(b.clip, 15);
        assert_eq!(b.audio, Some("meow"));
        assert!((b.audio_pitch - 1.188).abs() < 0.001);
        b.volume(0., true);
        assert!(b.audio_pitch > 1.);
        for _ in 0..40 {
            b.update(0.02, 0., 0., Options::default());
        }
        b.volume(0., true);
        assert_eq!(b.audio_pitch, 0.76);
    }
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
    fn wheel_keeps_direction_and_uncurls() {
        let mut b = Brain::new(0., 0.);
        b.wheel(-120);
        for _ in 0..15 {
            b.update(0.01, 0., 0., Options::default());
        }
        assert!(b.roll_angle < 0.);
        for _ in 0..500 {
            b.update(0.01, 0., 0., Options::default());
        }
        assert_eq!(b.roll_stage, 0);
        assert_ne!(b.clip, 16);
    }
    #[test]
    fn chase_roll() {
        let mut b = Brain::new(0., 0.);
        b.click(9, 150., 0.);
        for _ in 0..30 {
            b.update(0.02, 150., 0., Options::default());
            if b.clip == 9 {
                break;
            }
        }
        assert_eq!(b.clip, 9);
        b.release();
        b.wheel(120);
        b.update(0.02, 150., 0., Options::default());
        assert_eq!(b.clip, 16)
    }
}

#[cfg(test)]
mod settings_tests {
    use super::*;
    #[test]
    fn preserve_intent_and_recover_explicitly() {
        let prior="enabled=true\r\ncoat=0\r\nsize=0.9\r\ncompanion=true\r\nsound=false\r\nscroll=false\r\nshake=false\r\nnap=false\r\nvolume_reaction=false\r\n";
        let mut o = Options::parse(prior);
        assert_eq!(o.active_interactions(), 0);
        assert!(o.soft && o.enabled && o.companion);
        assert_eq!(Options::parse(&o.serialize()).active_interactions(), 0);
        o.restore_interactions();
        assert_eq!(o.active_interactions(), 5);
        assert!(o.companion && (o.size - 0.9).abs() < 0.001);
        assert_eq!(
            Options::parse("sound=damaged\r\nshake= TRUE \r\n").active_interactions(),
            5
        );
        assert_eq!(Options::parse("coat=5\n").coat, 5);
    }
}
