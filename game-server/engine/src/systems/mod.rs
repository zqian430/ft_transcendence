//! every system of the game simulation, run in this order by the Engine schedule:
//! clock → stat modifiers → buffs → carbs → card upgrades → passive upgrades → hand → player_commands
//! → special_events → spells → engage → attack → deaths → time limit → eliminated players → alliances → game over → movement → vision → sync

mod alliances;
mod carbs;
mod card_upgrades;
mod clock;
mod combat;
mod game_end;
mod hand;
mod movement;
mod passives;
mod player_commands;
mod resource_points;
mod special_events;
mod spells;
mod sync;
mod vision;

pub(crate) use alliances::enforce_alliances;
pub(crate) use carbs::{CarbsBoostEnd, CarbsRegen, regen_carbs, remove_expired_modifiers};
pub(crate) use card_upgrades::finish_card_upgrade;
pub(crate) use clock::{Every, GameClock, advance_clock, after};
pub(crate) use combat::{PlayersToEliminate, attack, eliminate_players, engage, remove_dead};
pub(crate) use game_end::{GameOver, announce_game_over, end_game_on_timeout};
pub(crate) use hand::{HandRefresh, refresh_hand};
pub(crate) use movement::move_units;
pub(crate) use passives::finish_passive_upgrade;
pub(crate) use player_commands::apply_commands;
pub(crate) use resource_points::update_resource_points;
pub(crate) use special_events::{
    EventNoise, LastEventCheck, ScheduledEvent, handle_events, random_event_noise,
};
pub(crate) use spells::{PendingSpells, SpellCast, apply_spells, remove_expired_buffs};
pub(crate) use sync::{KnownEntities, entity_state, sync_entities};
pub(crate) use vision::{VisionRefresh, update_vision};
