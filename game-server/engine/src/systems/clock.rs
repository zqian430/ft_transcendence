//! time of the simulation: every system reads the same GameClock during a tick

use std::time::{Duration, Instant};

use bevy_ecs::prelude::*;

/// time of the current tick, updated once per tick by `advance_clock`.
#[derive(Resource, Debug, Clone, Copy)]
pub struct GameClock {
    /// start of the game
    pub start: Instant,
    /// time of the current tick
    pub now: Instant,
    /// time elapsed since the previous tick (the tick interval can drift or skip)
    pub delta: Duration,
    /// number of ticks since the start
    pub tick: u64,
}

impl GameClock {
    pub fn new(start: Instant) -> Self {
        Self {
            start,
            now: start,
            delta: Duration::ZERO,
            tick: 0,
        }
    }

    /// time elapsed since the start of the game
    pub fn elapsed(&self) -> Duration {
        self.now.saturating_duration_since(self.start)
    }

    pub fn delta_secs(&self) -> f32 {
        self.delta.as_secs_f32()
    }

    /// moves the clock to `now`
    pub fn advance(&mut self, now: Instant) {
        self.delta = now.saturating_duration_since(self.now);
        self.now = now;
        self.tick += 1;
    }
}

/// something that happens every `interval`
#[derive(Debug, Clone, Copy)]
pub struct Every {
    last: Instant,
    pub interval: Duration,
}

impl Every {
    pub fn new(start: Instant, interval: Duration) -> Self {
        Self {
            last: start,
            interval,
        }
    }

    /// number of whole intervals elapsed since the last call (0 if none), consumes them
    pub fn elapsed_count(&mut self, now: Instant) -> u32 {
        if self.interval.is_zero() {
            return 0;
        }
        let mut count = 0;
        while now.saturating_duration_since(self.last) >= self.interval {
            self.last += self.interval;
            count += 1;
        }
        count
    }
}

/// moves the clock to the real time
pub(crate) fn advance_clock(mut clock: ResMut<GameClock>) {
    clock.advance(Instant::now());
}

/// run condition: true once `delay` has elapsed since the start of the game
pub(crate) fn after(delay: Duration) -> impl FnMut(Res<GameClock>) -> bool + Clone {
    move |clock: Res<GameClock>| clock.elapsed() >= delay
}
