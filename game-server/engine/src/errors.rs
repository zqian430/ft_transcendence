use std::fmt;

#[derive(Debug)]
pub enum Error {
    // Player
    UnknownPlayer(String),
    PlayerAlreadyAlly(String),
    PlayerIsNotAlly(String),
    TargetIsSelf,
    PlayerEliminated,

    // Elements
    ElementNotChose,
    ElementAlreadyChose,

    // Alliance
    RequestAlreadySend(String),
    RequestNotSend(String),
    TargetEliminated(String),
    NoOpponentLeft(String),

    // Cards
    UnknownCard(String),
    CardNotInHand(String),
    OutOfMap(f32, f32),
    NoPath(f32, f32),
    NotEnoughCarbs(f32, u32, String),
    NotYourTerritory(f32, f32),
    TooFarFromTerritory(f32, f32, u8),
    CellOccupied(f32, f32),
    CannotPlaceOnWater(f32, f32),
    BuildingTerrain(f32, f32),

    // Deployed entities
    UnknownEntity(u64),
    NotYourEntity(u64),
    NotAUnit(u64),

    // Card upgrade
    UpgradeLocked,
    UpgradeAlreadyUnlocked,
    UpgradeInProgress(String),
    CardNotInDeck(String),
    MaxCardLevel(String),
    NotEnoughCarbsForUpgrade(f32, u32),

    // Passive tree
    PassiveTreeLocked,
    PassiveTreeAlreadyUnlocked,
    PassiveUpgradeInProgress(String),
    UnknownPassive(String),
    PassiveAlreadyCompleted(String),
    PassiveParentNotCompleted(String, String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // Player
            Error::UnknownPlayer(name) => write!(f, "unknown player {}", name),
            Error::PlayerAlreadyAlly(name) => write!(f, "player {} is already an ally", name),
            Error::PlayerIsNotAlly(name) => write!(f, "player {} is not an ally", name),
            Error::TargetIsSelf => write!(f, "you cannot target yourself"),
            Error::PlayerEliminated => {
                write!(f, "you are eliminated, you can only watch the game")
            }

            // Elements
            Error::ElementNotChose => write!(f, "element is not chose"),
            Error::ElementAlreadyChose => write!(f, "element is already chose"),

            // Alliance
            Error::RequestAlreadySend(name) => {
                write!(f, "alliance request already send to player {}", name)
            }
            Error::RequestNotSend(name) => {
                write!(f, "alliance request not send by player {}", name)
            }
            Error::TargetEliminated(name) => write!(f, "player {} is eliminated", name),
            Error::NoOpponentLeft(name) => write!(
                f,
                "cannot ally with player {}: you or him would have no opponent left",
                name
            ),

            // Cards
            Error::UnknownCard(name) => write!(f, "unknown card {}", name),
            Error::CardNotInHand(name) => write!(f, "card {} is not in your hand", name),
            Error::OutOfMap(x, y) => write!(f, "position ({}, {}) is outside the map", x, y),
            Error::NoPath(x, y) => write!(f, "no path to the target ({}, {})", x, y),
            Error::NotEnoughCarbs(p_carbs, c_carbs, c_name) => write!(
                f,
                "not enough carbs (has {:.1} and '{}' card need {})",
                p_carbs, c_name, c_carbs
            ),
            Error::NotYourTerritory(x, y) => {
                write!(f, "position ({}, {}) is not in your territory", x, y)
            }
            Error::TooFarFromTerritory(x, y, range) => {
                write!(
                    f,
                    "position ({}, {}) is more than {} cells away from your territory",
                    x, y, range
                )
            }
            Error::CellOccupied(x, y) => {
                write!(f, "position ({}, {}) already has a building", x, y)
            }
            Error::CannotPlaceOnWater(x, y) => write!(f, "position ({}, {}) is on water", x, y),
            Error::BuildingTerrain(x, y) => {
                write!(
                    f,
                    "position ({}, {}): buildings only go on plain, desert or forest",
                    x, y
                )
            }
            Error::UnknownEntity(id) => write!(f, "unknown unit {} (dead or never seen)", id),
            Error::NotYourEntity(id) => write!(f, "unit {} is not yours", id),
            Error::NotAUnit(id) => write!(f, "{} is a building, only units can move", id),

            // Card upgrade
            Error::UpgradeLocked => write!(f, "card upgrade is not unlocked"),
            Error::UpgradeAlreadyUnlocked => write!(f, "card upgrade is already unlocked"),
            Error::UpgradeInProgress(name) => write!(f, "card {} is already being upgraded", name),
            Error::CardNotInDeck(name) => write!(f, "card {} is not in your deck", name),
            Error::MaxCardLevel(name) => write!(f, "card {} is already at max level", name),
            Error::NotEnoughCarbsForUpgrade(player_carbs, cost) => {
                write!(
                    f,
                    "not enough carbs (has {:.1} and the upgrade needs {})",
                    player_carbs, cost
                )
            }

            // Passive tree
            Error::PassiveTreeLocked => write!(f, "passive tree is not unlocked"),
            Error::PassiveTreeAlreadyUnlocked => write!(f, "passive tree is already unlocked"),
            Error::PassiveUpgradeInProgress(name) => {
                write!(f, "passive {} is already being upgraded", name)
            }
            Error::UnknownPassive(name) => write!(f, "unknown passive {}", name),
            Error::PassiveAlreadyCompleted(name) => {
                write!(f, "passive {} is already completed", name)
            }
            Error::PassiveParentNotCompleted(name, parent) => {
                write!(f, "passive {} needs {} to be completed first", name, parent)
            }
        }
    }
}
