
use std::{sync::Arc, time::{Instant, Duration}};
use bevy_ecs::prelude::Resource;

use crate::card::CardDatabase;
use crate::player::PlayerId;
use game_protocol::{GameEvent, GameMsg, SpecialGameEventKind};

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

/// event annoncé aux joueurs, exécuté à l'Instant donné
#[derive(Resource, Default)]
pub struct ScheduledEvent(pub Option<(SpecialGameEventKind, Instant)>);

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

#[derive(Resource, Default)]
pub struct Tick(pub u64);

/// when the elixir was last regenerated
#[derive(Resource)]
pub struct LastElixirRegen(pub Instant);

/// when the hand was last refresh
#[derive(Resource)]
pub struct LastHandRefresh(pub Instant);

/// when the event was last checked
#[derive(Resource)]
pub struct LastEventCheck(pub Instant);

/// délai aléatoire ajouté au prochain check d'event
#[derive(Resource)]
pub struct EventNoise(pub Duration);

/// moment où la partie a commencé
#[derive(Resource)]
pub struct GameStart(pub Instant);

/// end of the current elixir boost, if any
#[derive(Resource, Default)]
pub struct ElixirBoostEnd(pub Option<Instant>);


/// cards shared by every game
#[derive(Resource)]
pub struct Cards(pub Arc<CardDatabase>);
