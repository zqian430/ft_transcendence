use crate::card::{CardType, CardUpgradesState};
use crate::map::{Cell, Map};
use crate::passives::PassivesState;
use crate::utils::Element;
use hexx::Hex;
use serde::{Deserialize, Serialize};

// Chat
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type", content = "payload")]
pub enum ChatEvent {
    Global { from: String, text: String },
    Private { from: String, text: String },
}

// Matchmaking
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type", content = "payload")]
pub enum MatchmakingEvent {
    Joined {},
    Left {},
    MatchFound {
        teammates: Vec<String>,
        opponents: Vec<String>,
    },
}

/// why an alliance or an invitation was cancelled by the server
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllianceCancelReason {
    /// one of the two players is eliminated
    PlayerEliminated,
    /// a player would be allied with every opponent still playing
    NoOpponentLeft,
}

// Game
/// what a player knows about another player
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlayerState {
    pub name: String,
    pub element: Option<Element>,
    /// true if he is eliminated and only watches the game
    #[serde(default)]
    pub eliminated: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "payload")]
pub enum SpecialGameEvent {
    RobberGoblin,
    PicoloDeleteCard(u8),
    CarbsBoost(u8),
    /// the health of every unit and building was halved
    Nuke,
}

/// which special event is coming, without its datas (computed when it happens)
#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
#[serde(tag = "type", content = "payload")]
pub enum SpecialGameEventKind {
    RobberGoblin,
    PicoloDeleteCard,
    CarbsBoost,
    Nuke,
}

/// id of a deployed unit or building, stable for its whole life
pub type EntityId = u64;

/// a lasting spell effect on an entity
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct BuffState {
    /// name of the spell that gave it
    pub card: String,
    /// seconds before it ends
    pub seconds_left: f32,
}

/// everything a player knows about a deployed unit or building
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EntityState {
    pub id: EntityId,
    /// name of the owner, None for neutral entities (ex: game events)
    pub owner: Option<String>,
    /// name of the card it was deployed from
    pub card: String,
    /// world position (unit = hex radius, origin = center of hex (0, 0))
    pub x: f32,
    pub y: f32,
    pub health: u32,
    /// spell effects currently on it
    pub buffs: Vec<BuffState>,
}

/// new position, health and buffs of an entity already known by the player
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EntityUpdate {
    pub id: EntityId,
    pub x: f32,
    pub y: f32,
    pub health: u32,
    pub buffs: Vec<BuffState>,
}

/// one attack of a unit or building
#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct Attack {
    pub attacker: EntityId,
    /// the main target, even when the enemies around it are hit too
    pub target: EntityId,
}

/// carbs production multiplied for a short time; two boosts at the same time: x3 then x3 = x9
#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct ProductionBoost {
    pub multiplier: f32,
    pub remaining_secs: u16,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "payload")]
pub enum GameEvent {
    // Basic events
    ElementChosen {
        player: String,
        element: Element,
    },
    /// cells explored for the first time: their terrain is now known
    CellsRevealed {
        cells: Vec<(Hex, Cell)>,
        bases: Vec<Hex>,
        resources: Vec<Hex>,
    },
    /// changes of the cells the player sees right now (what stands on them is shown),
    /// the other explored cells only show their terrain
    VisionChanged {
        /// cells seen from now on
        visible: Vec<Hex>,
        /// cells no longer seen, back to the terrain only
        hidden: Vec<Hex>,
    },
    /// the player who holds a resource point he sees (a point starts neutral)
    ResourcePointTaken {
        cell: Hex,
        owner: String,
    },
    Error {
        message: String,
    },
    /// carbs the player gains per second, sent when it changes
    CarbsProduction {
        carbs_per_sec: f32,
    },
    /// the player destroyed a base: his own production is boosted
    ProductionBoostStarted(ProductionBoost),

    Snapshot {
        /// seconds left before the end of the game
        remaining_secs: u16,
        element: Option<Element>,
        /// 1 decimal at most, rounded down
        carbs: f32,
        /// most carbs the player can hold, with his bonuses
        max_carbs: f32,
        /// carbs the player gains per second
        carbs_per_sec: f32,
        /// boosts of the player that are not over
        production_boosts: Vec<ProductionBoost>,
        /// names of the playable cards
        hand: Vec<String>,
        /// carbs cost of each card of `hand`, with the element of the player
        hand_costs: Vec<u32>,
        teammates: Vec<PlayerState>,
        opponents: Vec<PlayerState>,
        invitations: Vec<String>,
        alliances: Vec<String>,
        map: Option<Map>,
        /// explored cells the player sees right now (replaces the previous ones)
        visible: Vec<Hex>,
        /// holder of each resource point the player sees right now
        resource_owners: Vec<(Hex, String)>,
        /// every unit and building the player currently sees (replaces the known ones)
        entities: Vec<EntityState>,
        card_upgrades: CardUpgradesState,
        passives: PassivesState,
        /// true if the player is eliminated and only watches the game
        #[serde(default)]
        eliminated: bool,
    },

    // Alliance events
    AllianceRequest {
        from: String,
    },
    AllianceAccepted {
        with: String,
    },
    AllianceRejected {
        with: String,
    },
    AllianceBroke {
        from: String,
    },
    /// the server cancelled the alliance with `with`, `message` explains it
    AllianceCancelled {
        with: String,
        reason: AllianceCancelReason,
        message: String,
    },
    /// the server cancelled the invitation `from` sent to `to` (sent to both)
    InvitationCancelled {
        from: String,
        to: String,
        reason: AllianceCancelReason,
        message: String,
    },

    /// new carbs amount of the player sent each time it changes
    CarbsChanged {
        carbs: f32,
        /// most carbs the player can hold, with his bonuses
        max_carbs: f32,
    },

    // Deck
    CardPlayed {
        player: String,
        card: String,
        x: f32,
        y: f32,
    },
    /// a spell with a delay was cast: its effect hits every entity within `radius` cells of (x, y) in `in_secs` seconds
    SpellIncoming {
        player: String,
        card: String,
        x: f32,
        y: f32,
        radius: u8,
        in_secs: u8,
    },
    NewHand {
        player: String,
        cards: Vec<String>,
        /// carbs cost of each card, with the element of the player
        costs: Vec<u32>,
    },

    CardUpgradeUnlocked {},
    CardUpgradeStarted {
        card: String,
        level: u8,
        duration: u16,
    },
    CardUpgraded {
        card: String,
        level: u8,
        card_info: CardType,
    },

    PassiveTreeUnlocked {},
    PassiveUpgradeStarted {
        node: String,
        duration: u16,
    },
    PassiveUpgradeFinished {
        node: String,
    },

    // Deployed units and buildings, sent at the end of each tick
    /// entities the player sees from now on (just deployed or entered his vision)
    EntitiesAppeared {
        entities: Vec<EntityState>,
    },
    /// known entities that moved or whose health changed
    EntitiesUpdated {
        entities: Vec<EntityUpdate>,
    },
    /// known entities that left the vision of the player (they still exist)
    EntitiesHidden {
        ids: Vec<EntityId>,
    },
    /// known entities removed from the game (dead, consumed...)
    EntitiesRemoved {
        ids: Vec<EntityId>,
    },
    /// attacks of this tick between two entities the player sees
    Attacks {
        attacks: Vec<Attack>,
    },
    /// the base of `player` was destroyed
    BaseDestroyed {
        player: String,
    },
    /// the game is over: names of the players of the winning team (empty if everybody lost)
    GameOver {
        winners: Vec<String>,
    },
    /// sent to everybody when `player` is eliminated
    PlayerEliminated {
        player: String,
    },

    // Special events
    SpecialGameEvent(SpecialGameEvent),
    /// a special event will happen in `in_secs` seconds
    SpecialGameEventIncoming {
        event: SpecialGameEventKind,
        in_secs: u8,
    },
}
