
use std::fmt;
use bevy_ecs::prelude::Entity;

#[derive(Debug)]
pub enum Error {
    // Player
    UnknownPlayer(String),
    PlayerAlreadyAlly(String),
    PlayerIsNotAlly(String),

    // Alliance
    RequestAlreadySend(String),
    RequestNotSend(String),

    // Datas
    SameEntity(Entity, Entity),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // Player
            Error::UnknownPlayer(name) => write!(f, "unknown player {}", name),
            Error::PlayerAlreadyAlly(name) => write!(f, "player {} is already an ally", name),
            Error::PlayerIsNotAlly(name) => write!(f, "player {} is not an ally", name),

            // Alliance
            Error::RequestAlreadySend(name) => write!(f, "alliance request already send to player {}", name),
            Error::RequestNotSend(name) => write!(f, "alliance request not send by player {}", name),

            // Datas
            Error::SameEntity(a, b) => write!(f, "entities {:?} and {:?} are the same", a, b),
        }
    }
}
