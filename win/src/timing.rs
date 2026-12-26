//! High-resolution wait on a private kernel timer. No timeBeginPeriod and no spin-wait.
use std::{
    ptr::null,
    time::{Duration, Instant},
};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, System::Threading::*};
pub struct Clock {
    pub handle: HANDLE,
    pub high_res: bool,
    interval: Duration,
    deadline: Option<Instant>,
}
impl Clock {
    pub unsafe fn new() -> Result<Self, String> {
        let mut h = CreateWaitableTimerExW(
            null(),
            null(),
            CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
            TIMER_ALL_ACCESS,
        );
        let high_res = !h.is_null();
        if h.is_null() {
            h = CreateWaitableTimerExW(null(), null(), 0, TIMER_ALL_ACCESS)
        }
        if h.is_null() {
            return Err("无法创建高精度或普通定时器".into());
        }
        Ok(Self {
            handle: h,
            high_res,
            interval: Duration::ZERO,
            deadline: None,
        })
    }
    pub fn schedule(&mut self, period: Duration, now: Instant) {
        if period.is_zero() {
            self.cancel();
            return;
        }
        let mut end = if self.interval != period {
            now + period
        } else {
            self.deadline.map(|d| d + period).unwrap_or(now + period)
        };
        if end <= now {
            let late = (now - end).as_nanos();
            let n = late / period.as_nanos() + 1;
            end += period.mul_f64(n as f64);
        }
        self.interval = period;
        self.deadline = Some(end);
        // Relative due time, 100 ns units. Kernel blocks until the timer fires.
        let ticks = ((end.saturating_duration_since(Instant::now()).as_nanos() + 99) / 100)
            .clamp(1, i64::MAX as u128) as i64;
        let due = -ticks;
        unsafe {
            SetWaitableTimer(self.handle, &due, 0, None, std::ptr::null(), 0);
        }
    }
    pub fn cancel(&mut self) {
        unsafe { CancelWaitableTimer(self.handle) };
        self.interval = Duration::ZERO;
        self.deadline = None;
    }
    pub fn is_active(&self) -> bool {
        self.deadline.is_some()
    }
}
impl Drop for Clock {
    fn drop(&mut self) {
        self.cancel();
        unsafe {
            CloseHandle(self.handle);
        }
    }
}
pub unsafe fn refresh_at(p: POINT) -> (HMONITOR, u32) {
    let m = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
    let mut mi: MONITORINFOEXW = std::mem::zeroed();
    mi.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    let mut dm: DEVMODEW = std::mem::zeroed();
    dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
    let hz = if GetMonitorInfoW(m, (&mut mi as *mut MONITORINFOEXW).cast()) != 0
        && EnumDisplaySettingsW(mi.szDevice.as_ptr(), ENUM_CURRENT_SETTINGS, &mut dm) != 0
    {
        dm.dmDisplayFrequency
    } else {
        60
    };
    (m, if hz <= 1 { 60 } else { hz.clamp(30, 300) })
}
