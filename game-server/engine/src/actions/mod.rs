//! what a player command does to the game (called by the `apply_commands` system)

use bevy_ecs::prelude::*;
use bevy_ecs::system::SystemParam;
use game_protocol::GameEvent;

use crate::cards::{Cards, Occupancy, Owner, Position, Unit};
use crate::exchange::EventTarget;
use crate::map::Map;
use crate::passives::Passives;
use crate::player::Names;
use crate::systems::{GameClock, PendingSpells};
use crate::territory::Territory;
use crate::vision::TemporaryVisions;

pub mod alliance;
pub mod card_upgrades;
pub mod cards;
pub mod elements;
pub mod passives;
pub mod snapshot;
mod utils;

pub use alliance::{accept_alliance, break_alliance, reject_alliance, request_alliance};
pub use card_upgrades::{unlock_card_upgrade, upgrade_card};
pub use cards::{play_card, update_card_target};
pub use elements::chose_element;
pub use passives::{unlock_passive_tree, upgrade_passive};
pub use snapshot::generate_snapshot;

/// events produced by an action
pub type Responses = Vec<(EventTarget, GameEvent)>;

/// everything of the world an action may need, besides the players
#[derive(SystemParam)]
pub struct ActionContext<'w, 's> {
    pub names: Res<'w, Names>,
    pub map: Res<'w, Map>,
    pub cards: Res<'w, Cards>,
    pub passives: Res<'w, Passives>,
    pub clock: Res<'w, GameClock>,
    pub territory: Res<'w, Territory>,
    pub occupancy: ResMut<'w, Occupancy>,
    pub spells: ResMut<'w, PendingSpells>,
    pub visions: ResMut<'w, TemporaryVisions>,
    /// every deployed unit and building: owner, position, and whether it is a unit
    pub deployed: Query<'w, 's, (Option<&'static Owner>, &'static Position, Has<Unit>)>,
    pub commands: Commands<'w, 's>,
}
