
use bevy_ecs::prelude::Component;
use game_protocol::Element;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Team(pub u8);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlayerId(pub u8);

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct Player {
    pub team: Team,
    pub element: Option<Element>,
}
