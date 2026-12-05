
use std::fmt;
use bevy_ecs::prelude::Entity;

#[derive(Debug)]
pub enum Error {
    // Player
    UnknownPlayer(u8),
    PlayerAlreadyAlly(u8),
    PlayerIsNotAlly(u8),

    // Alliance
    RequestAlreadySend(u8),
    RequestNotSend(u8),

    // Datas
    SameEntity(Entity, Entity),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // Player
            Error::UnknownPlayer(id) => write!(f, "unknown player {}", id),
            Error::PlayerAlreadyAlly(id) => write!(f, "player {} is already an ally", id),
            Error::PlayerIsNotAlly(id) => write!(f, "player {} is not an ally", id),

            // Alliance
            Error::RequestAlreadySend(id) => write!(f, "alliance request already send to player {}", id),
            Error::RequestNotSend(id) => write!(f, "alliance request not send by player {}", id),

            // Datas
            Error::SameEntity(a, b) => write!(f, "entities {:?} and {:?} are the same", a, b),
        }
    }
}
