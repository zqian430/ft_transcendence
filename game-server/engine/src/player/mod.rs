mod element;
mod stats;
pub use element::ElementBonus;
pub use stats::{ModifierType, PlayerStats, StatModifier};

use std::collections::HashSet;
use std::sync::Arc;

use crate::cards::Deck;
use bevy_ecs::prelude::{Component, Entity, Resource};
use game_protocol::Element;
use hexx::Hex;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Team(pub u8);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlayerId(pub u8);

#[derive(Component, Debug, Clone)]
pub struct Player {
    pub id: PlayerId,
    pub name: String,
    pub team: Team,
    pub element: Option<Element>,
    pub invitations: Vec<PlayerId>,
    pub alliances: Vec<PlayerId>,
    pub elixir: u32,
    pub stats: PlayerStats,
    pub deck: Deck,
    /// cells already seen by the player, the rest of the map isnt sent
    pub explored: HashSet<Hex>,
}

impl Player {
    /// bonus and malus of his element (none before he chooses it)
    pub fn element_bonus(&self) -> ElementBonus {
        ElementBonus::of(self.element)
    }
}

///index = playerId
#[derive(Resource)]
pub struct Players(pub Vec<Entity>);

#[derive(Debug)]
pub struct PlayerNames(pub(crate) Vec<String>);

impl PlayerNames {
    pub fn name_of(&self, id: PlayerId) -> Option<&str> {
        self.0.get(id.0 as usize).map(String::as_str)
    }

    pub fn id_of(&self, name: &str) -> Option<PlayerId> {
        self.0
            .iter()
            .position(|n| n == name)
            .map(|i| PlayerId(i as u8))
    }
}

/// names shared with the game task
#[derive(Resource)]
pub struct Names(pub Arc<PlayerNames>);
