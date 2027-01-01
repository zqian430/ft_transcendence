//! the connection was lost: tries again until game-server takes the player back

use std::time::Duration;

use bevy::prelude::*;

use super::ALREADY_CONNECTED;

const RETRY_SECONDS: f32 = 2.0;

/// game-server sends the match at once to a player who comes back to it:
/// after this time, there is no match any more
const ANSWER_SECONDS: f32 = 2.0;

/// game-server refuses the player until it sees that the old connection is dead (about 10 s).
/// Refused for longer than that: the account really plays in another tab
const MAX_REFUSALS: u32 = 10;

#[derive(Default)]
enum Step {
    /// connected, or never connected yet
    #[default]
    Idle,
    /// waits before the next try
    Wait(Timer),
    Connecting,
    /// the connection is open, but game-server can still refuse the player
    Opened(Timer),
}

/// what to do when the timer of a step ends
#[derive(Debug, PartialEq)]
pub enum Next {
    Connect,
    /// the player is back, but has no match
    NoMatch,
}

#[derive(Default)]
pub struct Reconnection {
    step: Step,
    refusals: u32,
}

impl Reconnection {
    pub fn is_active(&self) -> bool {
        !matches!(self.step, Step::Idle)
    }

    /// the connection closed or could not open. False: it is useless to try again
    pub fn retry(&mut self, close_code: Option<u16>) -> bool {
        if close_code == Some(ALREADY_CONNECTED) {
            self.refusals += 1;
            // refused on the first connection, not after a lost one: it is another tab
            if !self.is_active() || self.refusals > MAX_REFUSALS {
                self.stop();
                return false;
            }
        }
        self.step = Step::Wait(Timer::from_seconds(RETRY_SECONDS, TimerMode::Once));
        true
    }

    pub fn opened(&mut self) {
        self.step = Step::Opened(Timer::from_seconds(ANSWER_SECONDS, TimerMode::Once));
    }

    /// the player is back, or has to do something first
    pub fn stop(&mut self) {
        *self = Self::default();
    }

    pub fn tick(&mut self, delta: Duration) -> Option<Next> {
        let (Step::Wait(timer) | Step::Opened(timer)) = &mut self.step else {
            return None;
        };
        if !timer.tick(delta).is_finished() {
            return None;
        }
        if matches!(self.step, Step::Wait(_)) {
            self.step = Step::Connecting;
            Some(Next::Connect)
        } else {
            self.stop();
            Some(Next::NoMatch)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOST: Option<u16> = Some(1006);
    const REFUSED: Option<u16> = Some(ALREADY_CONNECTED);
    const LONG: Duration = Duration::from_secs(3);

    #[test]
    fn tries_again_until_the_player_is_back() {
        let mut reconnection = Reconnection::default();
        assert!(reconnection.retry(LOST));
        assert_eq!(reconnection.tick(Duration::from_millis(100)), None);
        assert_eq!(reconnection.tick(LONG), Some(Next::Connect));
        assert_eq!(reconnection.tick(LONG), None);
        // no network yet
        assert!(reconnection.retry(None));
        assert_eq!(reconnection.tick(LONG), Some(Next::Connect));
        reconnection.opened();
        assert_eq!(reconnection.tick(LONG), Some(Next::NoMatch));
        assert!(!reconnection.is_active());
    }

    #[test]
    fn a_refusal_after_a_lost_connection_is_not_final_at_once() {
        let mut reconnection = Reconnection::default();
        reconnection.retry(LOST);
        for _ in 0..MAX_REFUSALS {
            reconnection.opened();
            assert!(reconnection.retry(REFUSED));
        }
        reconnection.opened();
        assert!(!reconnection.retry(REFUSED));
        assert!(!reconnection.is_active());
    }

    #[test]
    fn a_refusal_on_the_first_connection_is_final() {
        assert!(!Reconnection::default().retry(REFUSED));
    }
}
