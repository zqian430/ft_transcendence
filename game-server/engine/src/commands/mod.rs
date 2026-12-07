
mod utils;
pub mod snapshot;
use game_protocol::GameEvent;
use crate::EventTarget;

/// events produced by a command
pub type Responses = Vec<(EventTarget, GameEvent)>;

pub mod elements;
pub mod cards;
pub mod alliance;

pub use snapshot::generate_snapshot;
pub use elements::chose_element;
pub use cards::play_card;
pub use alliance::{request_alliance, accept_alliance, reject_alliance, break_alliance};
