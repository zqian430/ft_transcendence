mod element;
mod passives;
mod stats;
pub use element::ElementBonus;
pub use passives::PassiveProgress;
pub use stats::{ModifierType, PlayerStats, StatModifier};

use std::collections::HashSet;
use std::sync::Arc;

use crate::cards::Deck;
use crate::constants::{CARBS_EPSILON, MAX_CARBS, UNIT_VISION_RADIUS};
use bevy_ecs::prelude::{Component, Entity, Resource};
use game_protocol::{Element, GameEvent};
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
    pub carbs: f32,
    pub stats: PlayerStats,
    /// carbs gained per second, sent to the player when it changes
    pub carbs_per_sec: f32,
    pub passives: PassiveProgress,
    pub deck: Deck,
    /// cells already seen by the player: their terrain is known, the rest of the map isnt sent
    pub explored: HashSet<Hex>,
    /// cells the player sees right now, with what stands on them (always explored)
    pub visible: HashSet<Hex>,
    /// true once his base is destroyed or he surrenders
    pub eliminated: bool,
}

impl Player {
    pub fn card_vision_radius(&self) -> u32 {
        UNIT_VISION_RADIUS + self.stats.vision_bonus()
    }

    pub fn max_carbs(&self) -> f32 {
        MAX_CARBS as f32 + self.stats.max_carbs_bonus()
    }

    /// true if he has at least `cost` carbs
    pub fn can_pay_carbs(&self, cost: u32) -> bool {
        self.carbs + CARBS_EPSILON >= cost as f32
    }

    /// removes `cost` carbs, never below 0
    pub fn pay_carbs(&mut self, cost: u32) {
        self.carbs = (self.carbs - cost as f32).max(0.0);
    }

    /// carbs sent to the client: 1 decimal at most
    pub fn convert_carbs_for_client(&self) -> f32 {
        ((self.carbs + CARBS_EPSILON) * 10.0).floor() / 10.0
    }

    /// bonus and malus of his element (none before he chooses it)
    pub fn element_bonus(&self) -> ElementBonus {
        ElementBonus::of(self.element)
    }

    /// carbs cost of each card of the hand, with his element
    pub fn hand_costs(&self) -> Vec<u32> {
        let bonus = self.element_bonus();
        self.deck
            .get_hand_names()
            .iter()
            .map(|name| {
                self.deck
                    .hand_contains_card(name)
                    .map_or(0, |card| bonus.cost_of(card.cost))
            })
            .collect()
    }

    /// his current hand, sent to him when it changes
    pub fn new_hand_event(&self) -> GameEvent {
        GameEvent::NewHand {
            player: self.name.clone(),
            cards: self.deck.get_hand_names(),
            costs: self.hand_costs(),
        }
    }

    /// his current carbs, sent to him when they change
    pub fn carbs_changed_event(&self) -> GameEvent {
        GameEvent::CarbsChanged {
            carbs: self.convert_carbs_for_client(),
            max_carbs: self.max_carbs(),
        }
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
