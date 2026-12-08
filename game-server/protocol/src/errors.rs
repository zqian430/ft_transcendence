use std::fmt;

#[derive(Debug)]
pub enum Error {
    // Player
    UnknownPlayer(String),
    PlayerAlreadyAlly(String),
    PlayerIsNotAlly(String),
    TargetIsSelf,

    // Alliance
    RequestAlreadySend(String),
    RequestNotSend(String),

    // Cards
    UnknownCard(String),
    CardNotInHand(String),
    OutOfMap(f32, f32),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // Player
            Error::UnknownPlayer(name) => write!(f, "unknown player {}", name),
            Error::PlayerAlreadyAlly(name) => write!(f, "player {} is already an ally", name),
            Error::PlayerIsNotAlly(name) => write!(f, "player {} is not an ally", name),
            Error::TargetIsSelf => write!(f, "you cannot target yourself"),

            // Alliance
            Error::RequestAlreadySend(name) => {
                write!(f, "alliance request already send to player {}", name)
            }
            Error::RequestNotSend(name) => {
                write!(f, "alliance request not send by player {}", name)
            }

            // Cards
            Error::UnknownCard(name) => write!(f, "unknown card {}", name),
            Error::CardNotInHand(name) => write!(f, "card {} is not in your hand", name),
            Error::OutOfMap(x, y) => write!(f, "position ({}, {}) is outside the map", x, y),
        }
    }
}
