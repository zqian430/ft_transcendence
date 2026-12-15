pub mod snapshot;
mod utils;
use crate::EventTarget;
use game_protocol::GameEvent;

/// events produced by a command
pub type Responses = Vec<(EventTarget, GameEvent)>;

pub mod alliance;
pub mod cards;
pub mod elements;
pub mod card_upgrades;

pub use alliance::{accept_alliance, break_alliance, reject_alliance, request_alliance};
pub use cards::play_card;
pub use elements::chose_element;
pub use card_upgrades::{unlock_card_upgrade, upgrade_card};
pub use snapshot::generate_snapshot;
