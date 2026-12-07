
use bevy_ecs::prelude::{Entity, Component, Resource};
use game_protocol::Element;
use crate::Deck;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Team(pub u8);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlayerId(pub u8);

#[derive(Component, Debug, Clone)]
pub struct Player {
    pub team: Team,
    pub element: Option<Element>,
    pub invitations: Vec<PlayerId>,
    pub alliances: Vec<PlayerId>,
    pub deck: Deck,
}

///index = playerId
#[derive(Resource)]
pub struct Players(pub Vec<Entity>);
