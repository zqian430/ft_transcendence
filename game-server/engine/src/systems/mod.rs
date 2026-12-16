//! every system of the game simulation, run in this order by the Engine schedule:
//! clock → stat modifiers → buffs → elixir → card upgrades → passive upgrades → hand → player_commands
//! → special_events → spells → engage → attack → deaths → movement → vision → sync

mod card_upgrades;
mod clock;
mod combat;
mod elixir;
mod hand;
mod movement;
mod passives;
mod player_commands;
mod special_events;
mod spells;
mod sync;
mod vision;

pub(crate) use card_upgrades::finish_card_upgrade;
pub(crate) use clock::{Every, GameClock, advance_clock, after};
pub(crate) use combat::{attack, engage, remove_dead};
pub(crate) use elixir::{ElixirBoostEnd, ElixirRegen, regen_elixir, remove_expired_modifiers};
pub(crate) use hand::{HandRefresh, refresh_hand};
pub(crate) use movement::move_units;
pub(crate) use passives::finish_passive_upgrade;
pub(crate) use player_commands::apply_commands;
pub(crate) use special_events::{
    EventNoise, LastEventCheck, ScheduledEvent, handle_events, random_event_noise,
};
pub(crate) use spells::{PendingSpells, SpellCast, apply_spells, remove_expired_buffs};
pub(crate) use sync::{KnownEntities, entity_state, sync_entities};
pub(crate) use vision::update_vision;
