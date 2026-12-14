//! time of the simulation: every system reads the same GameClock during a tick

use std::time::{Duration, Instant};

use bevy_ecs::prelude::*;

/// time of the current tick, updated once per tick by `advance_clock`.
/// systems must use `now` instead of `Instant::now()`, so a whole tick sees the same time
/// and tests can move the time forward by hand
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
        Self { start, now: start, delta: Duration::ZERO, tick: 0 }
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
        Self { last: start, interval }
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

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{Every, GameClock};

    #[test]
    fn every_counts_whole_intervals_once() {
        let start = Instant::now();
        let mut every = Every::new(start, Duration::from_secs(1));
        assert_eq!(every.elapsed_count(start + Duration::from_millis(999)), 0);
        assert_eq!(every.elapsed_count(start + Duration::from_millis(2500)), 2);
        // the half second left is kept for the next call
        assert_eq!(every.elapsed_count(start + Duration::from_millis(2500)), 0);
        assert_eq!(every.elapsed_count(start + Duration::from_millis(3000)), 1);
    }

    #[test]
    fn every_with_zero_interval_never_fires() {
        let start = Instant::now();
        let mut every = Every::new(start, Duration::ZERO);
        assert_eq!(every.elapsed_count(start + Duration::from_secs(5)), 0);
    }

    #[test]
    fn clock_advance() {
        let start = Instant::now();
        let mut clock = GameClock::new(start);
        clock.advance(start + Duration::from_millis(16));
        clock.advance(start + Duration::from_millis(50));
        assert_eq!(clock.tick, 2);
        assert_eq!(clock.delta, Duration::from_millis(34));
        assert_eq!(clock.elapsed(), Duration::from_millis(50));
    }
}
