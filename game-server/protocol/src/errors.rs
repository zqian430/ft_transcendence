
use std::fmt;

#[derive(Debug)]
pub enum Error {
    // Player
    UnknownPlayer(u8),
    PlayerAlreadyAlly(u8),
    PlayerIsNotAlly(u8),
    TargetIsSelf,

    // Alliance
    RequestAlreadySend(u8),
    RequestNotSend(u8),

    // Cards
    UnknownCard(String),
    CardNotInHand(String),
    OutOfMap(f32, f32),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // Player
            Error::UnknownPlayer(id) => write!(f, "unknown player {}", id),
            Error::PlayerAlreadyAlly(id) => write!(f, "player {} is already an ally", id),
            Error::PlayerIsNotAlly(id) => write!(f, "player {} is not an ally", id),
            Error::TargetIsSelf => write!(f, "you cannot target yourself"),

            // Alliance
            Error::RequestAlreadySend(id) => write!(f, "alliance request already send to player {}", id),
            Error::RequestNotSend(id) => write!(f, "alliance request not send by player {}", id),

            // Cards
            Error::UnknownCard(name) => write!(f, "unknown card {}", name),
            Error::CardNotInHand(name) => write!(f, "card {} is not in your hand", name),
            Error::OutOfMap(x, y) => write!(f, "position ({}, {}) is outside the map", x, y),
        }
    }
}
