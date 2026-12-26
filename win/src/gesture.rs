//! MIT wxwxOk CatStateMachine.swift: 0.62-second stroke window and three-tier gesture classifier.
use std::collections::VecDeque;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    None,
    Spin,
    Purr,
    Tease,
}
#[derive(Clone, Default)]
pub struct Motion {
    samples: VecDeque<(f32, f32, f32)>,
    clock: f32,
    pub cooldown: f32,
}
impl Motion {
    pub fn reset(&mut self) {
        self.samples.clear();
    }
    pub fn advance(
        &mut self,
        dt: f32,
        x: f32,
        y: f32,
        enabled: bool,
        teasing: bool,
        locked: bool,
    ) -> Gesture {
        self.clock += dt;
        self.cooldown = (self.cooldown - dt).max(0.);
        if !enabled {
            self.reset();
            return Gesture::None;
        }
        if self
            .samples
            .back()
            .is_some_and(|p| self.clock - p.0 < 0.008)
        {
            return Gesture::None;
        }
        self.samples.push_back((self.clock, x, y));
        while self
            .samples
            .front()
            .is_some_and(|s| self.clock - s.0 > 0.62)
        {
            self.samples.pop_front();
        }
        if self.samples.len() < 6 || self.cooldown > 0. || locked {
            return Gesture::None;
        }
        let &(first, x0, y0) = self.samples.front().unwrap();
        let mut lo = (x0, y0);
        let mut hi = lo;
        let mut prev = lo;
        let mut stroke = lo;
        let mut last = None::<(f32, f32)>;
        let mut path = 0.;
        let mut reversals = 0;
        for &(_, x, y) in self.samples.iter().skip(1) {
            path += (x - prev.0).hypot(y - prev.1);
            prev = (x, y);
            lo.0 = lo.0.min(x);
            lo.1 = lo.1.min(y);
            hi.0 = hi.0.max(x);
            hi.1 = hi.1.max(y);
            let (sx, sy) = (x - stroke.0, y - stroke.1);
            let length = sx.hypot(sy);
            if length >= 16. {
                let dir = (sx / length, sy / length);
                if last.is_some_and(|(a, b)| a * dir.0 + b * dir.1 < -0.45) {
                    reversals += 1;
                }
                last = Some(dir);
                stroke = (x, y);
            }
        }
        let speed = path / (self.clock - first).max(0.15);
        let span = (hi.0 - lo.0).hypot(hi.1 - lo.1);
        if reversals >= 4 && path >= 520. && speed >= 1350. {
            self.cooldown = 2.2;
            self.reset();
            Gesture::Spin
        } else if !teasing
            && reversals >= 3
            && span <= 80.
            && path >= 120.
            && path < 520.
            && speed >= 220.
        {
            self.cooldown = 2.;
            self.reset();
            Gesture::Purr
        } else if !teasing && reversals >= 2 && span >= 85. && speed >= 360. && speed < 1450. {
            Gesture::Tease
        } else {
            Gesture::None
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn run(hz: f32, amp: f32, hz_wave: f32) -> Gesture {
        let mut m = Motion::default();
        for n in 0..(hz * 1.1) as usize {
            let t = n as f32 / hz;
            let x = (t * hz_wave * std::f32::consts::TAU).sin() * amp;
            let v = m.advance(1. / hz, x, 0., true, false, false);
            if v != Gesture::None {
                return v;
            }
        }
        Gesture::None
    }
    #[test]
    fn gestures_independent_of_fps() {
        for hz in [60., 165., 300.] {
            assert_eq!(run(hz, 28., 7.), Gesture::Purr, "purr {hz}");
            assert_eq!(run(hz, 65., 2.8), Gesture::Tease, "tease {hz}");
            assert_eq!(run(hz, 100., 10.), Gesture::Spin, "spin {hz}");
        }
    }
}
