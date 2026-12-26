//! Device notifications and audio rendering are off the UI/render thread.
use crate::{
    brain::Options,
    sound::Sound,
    volume::{unpack, Monitor, NONE},
};
use std::{
    sync::{
        atomic::{AtomicU32, AtomicU64, Ordering},
        mpsc, Arc,
    },
    thread,
    time::{Duration, Instant},
};
enum Command {
    Stop,
    Cue(&'static str, Options, f32),
    Watch(bool),
    Quit,
}
pub struct Audio {
    tx: Option<mpsc::Sender<Command>>,
    thread: Option<thread::JoinHandle<()>>,
    level: Arc<AtomicU32>,
    pub looping: bool,
    watching: bool,
    counts: Arc<[AtomicU64; 3]>,
}
impl Audio {
    pub fn new(watch: bool) -> Self {
        let (tx, rx) = mpsc::channel();
        let level = Arc::new(AtomicU32::new(NONE));
        let changed = level.clone();
        let counts = Arc::new(std::array::from_fn(|_| AtomicU64::new(0)));
        let stats = counts.clone();
        let thread = thread::Builder::new()
            .name("cat-audio".into())
            .stack_size(512 * 1024)
            .spawn(move || {
                let mut audio = Sound::new();
                let mut monitor = Monitor::new();
                let mut watch = watch;
                let mut next = Instant::now();
                loop {
                    if watch && Instant::now() >= next {
                        if let Some(v) = monitor.poll() {
                            stats[0].fetch_add(1, Ordering::Relaxed);
                            changed.store(v, Ordering::Release);
                        }
                        next = Instant::now() + Duration::from_millis(100);
                    }
                    let item = if watch {
                        rx.recv_timeout(next.saturating_duration_since(Instant::now()))
                            .map_err(|e| e == mpsc::RecvTimeoutError::Disconnected)
                    } else {
                        rx.recv().map_err(|_| true)
                    };
                    match item {
                        Ok(Command::Quit) | Err(true) => break,
                        Err(false) => (),
                        Ok(Command::Stop) => audio.stop(),
                        Ok(Command::Cue(c, o, pitch)) => {
                            if o.sound && o.volume > 0 {
                                stats[1].fetch_add(1, Ordering::Relaxed);
                                if audio.cue(c, o, pitch) {
                                    stats[2].fetch_add(1, Ordering::Relaxed);
                                }
                            }
                        }
                        Ok(Command::Watch(b)) => {
                            watch = b;
                            if !b {
                                monitor.stop();
                                changed.store(NONE, Ordering::Relaxed);
                            } else {
                                next = Instant::now();
                            }
                        }
                    }
                }
            })
            .ok();
        Self {
            tx: thread.as_ref().map(|_| tx),
            thread,
            level,
            looping: false,
            watching: watch,
            counts,
        }
    }
    fn push(&self, c: Command) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(c);
        }
    }
    pub fn stop(&mut self) {
        self.push(Command::Stop);
        self.looping = false;
    }
    pub fn cue(&mut self, c: &'static str, o: Options, pitch: f32) {
        self.push(Command::Cue(c, o, pitch));
        self.looping = matches!(c, "purr" | "rub" | "roll" | "sleep") && o.sound && o.volume > 0;
    }
    pub fn watch(&mut self, b: bool) {
        if self.watching != b {
            self.watching = b;
            self.push(Command::Watch(b));
        }
    }
    pub fn counts(&self) -> [u64; 3] {
        self.counts.each_ref().map(|n| n.load(Ordering::Relaxed))
    }
    pub fn poll(&self) -> Option<(f32, bool)> {
        unpack(self.level.swap(NONE, Ordering::AcqRel))
    }
}
impl Drop for Audio {
    fn drop(&mut self) {
        self.push(Command::Quit);
        self.tx = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
