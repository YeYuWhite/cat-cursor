//! Companion perches follow approach history rather than a fixed right-hand offset.
//! Body-origin candidates are converted to paw-hotspot targets using the actual rig projection.
use crate::rig::{project, V};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug)]
pub struct WorkArea {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}
impl WorkArea {
    pub fn from_bounds(a: [f32; 4]) -> Option<Self> {
        (a.iter().all(|v| v.is_finite()) && a[2] > a[0] && a[3] > a[1]).then_some(Self {
            left: a[0],
            top: a[1],
            right: a[2],
            bottom: a[3],
        })
    }
    fn safe_body(self, p: (f32, f32), s: f32) -> ((f32, f32), f32) {
        // Conservative bounds of the rig including its tail and head (without clipping
        // the cursor or shrinking the user's selected cat). On very small work areas,
        // select the best visible center rather than inventing invalid bounds.
        let midx = (self.left + self.right) * 0.5;
        let midy = (self.top + self.bottom) * 0.5;
        let xmin = (self.left + 68. * s).min(midx);
        let xmax = (self.right - 68. * s).max(midx);
        let ymin = (self.top + 100. * s).min(midy);
        let ymax = (self.bottom - 34. * s).max(midy);
        let c = (p.0.clamp(xmin, xmax), p.1.clamp(ymin, ymax));
        (c, (c.0 - p.0).hypot(c.1 - p.1))
    }
}
const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
// Screen directions; yaw is inward-facing with a mild front-facing bias on both sides.
const SLOTS: [(f32, f32, f32, f32); 8] = [
    (1., 0., -0.90, 8.),
    (D, D, -2.02, 3.),
    (0., 1., -2.67, 0.),
    (-D, D, 2.02, 0.),
    (-1., 0., 0.90, 0.),
    (-D, -D, 0.58, 0.),
    (0., -1., 0., 0.),
    (D, -D, -0.58, 3.),
];
pub const NAMES: [&str; 8] = [
    "right",
    "lower-right",
    "below",
    "lower-left",
    "left",
    "upper-left",
    "above",
    "upper-right",
];

#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub hotspot: (f32, f32),
    pub body: (f32, f32),
    pub yaw: f32,
    pub slot: usize,
    pub overflow: f32,
    score: f32,
}
#[derive(Clone, Debug)]
pub struct Dock {
    pub area: Option<WorkArea>,
    pub slot: Option<usize>,
    elapsed: f32,
    chosen_pointer: (f32, f32),
    velocity: (f32, f32),
    pub last: Option<Target>,
}
impl Default for Dock {
    fn default() -> Self {
        Self {
            area: None,
            slot: None,
            elapsed: 0.,
            chosen_pointer: (0., 0.),
            velocity: (0., 0.),
            last: None,
        }
    }
}
impl Dock {
    pub fn reset(&mut self) {
        self.slot = None;
        self.elapsed = 0.;
        self.velocity = (0., 0.);
        self.last = None;
    }
    pub fn body_origin(hotspot: (f32, f32), yaw: f32, s: f32) -> (f32, f32) {
        let a = project(V(0., 0., 41.8).yaw(yaw));
        (hotspot.0 - a.0 * s, hotspot.1 - a.1 * s)
    }
    pub fn update(
        &mut self,
        dt: f32,
        p: (f32, f32),
        step: (f32, f32),
        hotspot: (f32, f32),
        yaw: f32,
        size: f32,
        unit: f32,
        quiet: bool,
        pinned: bool,
    ) -> Target {
        let s = (46. / 60.) * size * unit;
        let body = Self::body_origin(hotspot, yaw, s);
        let v = (step.0 / dt / unit, step.1 / dt / unit);
        let a = 1. - (-dt * 12.).exp();
        self.velocity.0 += (v.0.clamp(-1800., 1800.) - self.velocity.0) * a;
        self.velocity.1 += (v.1.clamp(-1800., 1800.) - self.velocity.1) * a;
        let vel = self.velocity.0.hypot(self.velocity.1);
        let recent = if vel > 0.1 {
            (self.velocity.0 / vel, self.velocity.1 / vel)
        } else {
            (0., 0.)
        };
        let rec_weight = (vel / 320.).clamp(0., 1.);
        self.elapsed += dt;
        let radius_x = (12. + 42. * size) * unit;
        let radius_y = (12. + 36. * size) * unit;
        let origin_y = 24. * s;
        let clear = (16. + 11. * size) * unit;
        let targets: [Target; 8] = std::array::from_fn(|i| {
            let (ux, uy, face, bias) = SLOTS[i];
            let ideal = (p.0 + ux * radius_x, p.1 + uy * radius_y + origin_y);
            let (center, overflow) = self
                .area
                .map(|b| b.safe_body(ideal, s))
                .unwrap_or((ideal, 0.));
            // Measure actual model origin, not merely the anchor/hotspot.
            let distance = (body.0 - center.0).hypot(body.1 - center.1) / unit;
            let (ax, ay) = (body.0 - p.0, body.1 - p.1 - origin_y);
            let (bx, by) = (center.0 - p.0, center.1 - p.1 - origin_y);
            let (dx, dy) = (bx - ax, by - ay);
            let t = (-(ax * dx + ay * dy) / (dx * dx + dy * dy).max(0.01)).clamp(0., 1.);
            let nearest = (ax + dx * t).hypot(ay + dy * t);
            // Avoid needlessly crossing the pointer to reach an equivalent perch.
            let crossing = if ax.hypot(ay) > clear && bx.hypot(by) > clear {
                (clear - nearest).max(0.) * 1.6 / unit
            } else {
                0.
            };
            let edge = overflow / unit;
            let score = distance - bias
                + 9. * rec_weight * (ux * recent.0 + uy * recent.1)
                + crossing
                + edge * 3.5
                + if edge > 2. { 42. } else { 0. };
            let pa = project(V(0., 0., 41.8).yaw(face));
            Target {
                hotspot: (center.0 + pa.0 * s, center.1 + pa.1 * s),
                body: center,
                yaw: face,
                slot: i,
                overflow: edge,
                score,
            }
        });
        let best = *targets
            .iter()
            .min_by(|a, b| a.score.total_cmp(&b.score))
            .unwrap();
        let choice = if let Some(i) = self.slot {
            let prior = targets[i];
            let unsafe_prior = prior.overflow > 3. && best.overflow + 2. < prior.overflow;
            let travel = (p.0 - self.chosen_pointer.0).hypot(p.1 - self.chosen_pointer.1) / unit;
            // Keep the seat under small movements and while a paw/other animation is pinned.
            // A real approach from a different side can overcome this modest hysteresis.
            let moving = travel > 10. && (vel > 12. || !quiet);
            let improve = prior.score - best.score;
            if unsafe_prior
                || (!pinned && !quiet && self.elapsed >= 0.21 && moving && improve > 10.)
            {
                best
            } else {
                prior
            }
        } else {
            best
        };
        if self.slot != Some(choice.slot) {
            self.slot = Some(choice.slot);
            self.chosen_pointer = p;
            self.elapsed = 0.;
        }
        self.last = Some(choice);
        choice
    }
}
// Keep test names and angles explicit; no randomness or time-dependent user input.
#[allow(dead_code)]
fn shortest(a: f32, b: f32) -> f32 {
    (b - a + PI).rem_euclid(2. * PI) - PI
}
