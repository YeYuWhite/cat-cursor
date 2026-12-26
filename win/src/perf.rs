//! QA instrumentation only; normal operation collects no frame history or input log.
use std::{
    mem::{size_of, zeroed},
    ptr::null_mut,
    time::Instant,
};
use windows_sys::Win32::Graphics::Dwm::*;
#[derive(Default)]
pub struct Perf {
    pub intervals: Vec<f64>,
    pub costs: Vec<f64>,
    pub started: Option<Instant>,
    last: Option<Instant>,
    first: Option<DisplayTiming>,
}
struct DisplayTiming {
    refresh: u64,
    displayed: u64,
    late: u64,
    dropped: u64,
    hz: f64,
}
unsafe fn get_timing() -> Option<DisplayTiming> {
    let mut t: DWM_TIMING_INFO = zeroed();
    t.cbSize = size_of::<DWM_TIMING_INFO>() as u32;
    if DwmGetCompositionTimingInfo(null_mut(), &mut t) < 0 {
        return None;
    }
    Some(DisplayTiming {
        refresh: t.cRefresh,
        displayed: t.cFrameDisplayed,
        late: t.cFramesLate,
        dropped: t.cFramesDropped,
        hz: t.rateRefresh.uiNumerator as f64 / t.rateRefresh.uiDenominator.max(1) as f64,
    })
}
impl Perf {
    pub fn start(&mut self, now: Instant) {
        self.started = Some(now);
        self.first = unsafe { get_timing() };
    }
    pub fn observe(&mut self, frame_start: Instant) {
        let now = Instant::now();
        if let Some(last) = self.last.replace(now) {
            self.intervals.push((now - last).as_secs_f64() * 1000.);
        }
        self.costs.push((now - frame_start).as_secs_f64() * 1000.);
    }
    pub fn summary(&mut self) -> String {
        fn percentile(v: &mut [f64], p: f64) -> f64 {
            if v.is_empty() {
                return 0.;
            }
            v.sort_unstable_by(f64::total_cmp);
            v[((v.len() - 1) as f64 * p).ceil() as usize]
        }
        let time = self
            .started
            .map(|s| s.elapsed().as_secs_f64())
            .unwrap_or(1.)
            .max(0.001);
        let p50 = percentile(&mut self.intervals, 0.5);
        let p95 = percentile(&mut self.intervals, 0.95);
        let p99 = percentile(&mut self.intervals, 0.99);
        let cost50 = percentile(&mut self.costs, 0.5);
        let cost99 = percentile(&mut self.costs, 0.99);
        let mut s=format!(",\"interval_p50_ms\":{p50:.3},\"interval_p95_ms\":{p95:.3},\"interval_p99_ms\":{p99:.3},\"frame_cost_p50_ms\":{cost50:.3},\"frame_cost_p99_ms\":{cost99:.3},\"frames_over_10ms\":{}",self.intervals.iter().filter(|&&v|v>10.).count());
        if let (Some(a), Some(b)) = (&self.first, unsafe { get_timing() }) {
            s.push_str(&format!(",\"dwm_global_refresh_hz\":{:.2},\"dwm_global_refresh_rate\":{:.2},\"dwm_global_display_rate\":{:.2},\"dwm_global_late_delta\":{},\"dwm_global_drop_delta\":{}",b.hz,b.refresh.saturating_sub(a.refresh) as f64/time,b.displayed.saturating_sub(a.displayed) as f64/time,b.late.saturating_sub(a.late),b.dropped.saturating_sub(a.dropped)));
        }
        s
    }
}
