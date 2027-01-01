//! data exchanged between the engine and the game server: commands in, events out

use bevy_ecs::prelude::Resource;
use game_protocol::{GameEvent, GameMsg};

use crate::player::PlayerId;

/// a command sent by a player
#[derive(Debug, Clone)]
pub struct GameCommand {
    pub player: PlayerId,
    pub msg: GameMsg,
}

/// recipient(s) of an outgoing engine event
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventTarget {
    Player(PlayerId),
    All,
}

/// an event produced by the engine during a tick
#[derive(Debug, Clone)]
pub struct OutgoingEvent {
    pub target: EventTarget,
    pub event: GameEvent,
}

/// commands waiting for the next tick
#[derive(Resource, Default)]
pub struct PendingCommands(pub Vec<GameCommand>);

/// events produced during the current tick
#[derive(Resource, Default)]
pub struct PendingEvents(pub Vec<OutgoingEvent>);

/// players who must receive a snapshot at the end of the tick
#[derive(Resource, Default)]
pub struct PendingSnapshots(pub Vec<PlayerId>);
