use std::time::{Duration, Instant};

use nortech_core::{
    TICK_PER_SECOND,
    mods::{HookCtx, Mod},
    registrar::Registrar,
};

pub struct TickPerf {
    count_until_log: usize,
    duration: Duration,
    tick: usize,
    last: Instant,
}

impl TickPerf {
    pub fn new(count_until_log: usize) -> Self {
        Self {
            count_until_log,
            tick: 0,
            duration: Duration::ZERO,
            last: Instant::now(),
        }
    }

    fn budget() -> Duration {
        Duration::new(1, 0) / TICK_PER_SECOND
    }
}

impl Default for TickPerf {
    fn default() -> Self {
        Self::new(100)
    }
}

impl TickPerf {
    pub fn reset(&mut self) {
        self.duration = Duration::ZERO;
        self.tick = 0;
    }
}

impl Mod for TickPerf {
    fn namespace(&self) -> &'static str {
        "utils"
    }

    fn register(&self, _r: &mut Registrar) {}

    fn on_tick_begin(&mut self, _ctx: &mut HookCtx) {
        self.last = Instant::now();
    }

    fn on_tick_end(&mut self, _ctx: &mut HookCtx) {
        let elapsed = self.last.elapsed();
        self.duration += elapsed;
        if self.tick >= self.count_until_log {
            let average = self.duration / self.count_until_log as u32;
            let budget = Self::budget();
            println!(
                "[tick-perf] {:?} elapsed over {} ticks. Average: {:?}, budget: {:?}",
                self.duration, self.count_until_log, average, budget,
            );
            self.reset();
        } else {
            self.tick += 1;
        }
    }

    // let Some(last) = self.last_log else {
    //     self.set_now();
    //     return;
    // };
}
