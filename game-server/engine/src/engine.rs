//! simulation of one game

use std::sync::Arc;

use bevy_ecs::{prelude::*, schedule::SingleThreadedExecutor};
use game_protocol::GameMsg;
use tracing::{info, warn};

use crate::card::CardDatabase;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlayerId(pub u8);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Team(pub u8);

/// a command sent by a player
#[derive(Debug, Clone)]
pub struct GameCommand {
    pub player: PlayerId,
    pub msg: GameMsg,
}

///index = playerId
#[derive(Resource)]
struct Players(Vec<Entity>);

/// commands waiting for the next tick
#[derive(Resource, Default)]
struct PendingCommands(Vec<GameCommand>);

#[derive(Resource, Default)]
struct Tick(u64);

/// cards shared by every game
#[derive(Resource)]
pub struct Cards(pub Arc<CardDatabase>);

pub struct Engine {
    world: World,
    schedule: Schedule,
}

impl Engine {
    /// teams must list 0..nb_players in order, team 0 first
    pub fn new(teams: &[Vec<PlayerId>; 2], cards: Arc<CardDatabase>) -> Self {
        let mut world = World::new();
        world.init_resource::<Tick>();
        world.init_resource::<PendingCommands>();
        world.insert_resource(Cards(cards));

        let mut players = Vec::new();
        for (team, ids) in teams.iter().enumerate() {
            for &id in ids {
                debug_assert_eq!(id.0 as usize, players.len(), "PlayerIds must be in order");
                players.push(world.spawn((id, Team(team as u8))).id());
            }
        }
        world.insert_resource(Players(players));

        let mut schedule = Schedule::default();
        schedule.set_executor(SingleThreadedExecutor::new());
        schedule.add_systems((advance_tick, apply_commands).chain());

        Self { world, schedule }
    }

    /// add this command to the pending commands
    pub fn push_command(&mut self, cmd: GameCommand) {
        self.world.resource_mut::<PendingCommands>().0.push(cmd);
    }

    /// simulate one tick
    pub fn tick(&mut self) {
        self.schedule.run(&mut self.world);
        self.world.clear_trackers();
    }
}

fn advance_tick(mut tick: ResMut<Tick>) {
    tick.0 += 1;
}

fn apply_commands(mut pending: ResMut<PendingCommands>, players: Res<Players>) {
    for GameCommand { player, msg } in pending.0.drain(..) {
        let Some(&_entity) = players.0.get(player.0 as usize) else {
            warn!("command from unknown player {}", player.0);
            continue;
        };
        match msg {
            GameMsg::Surrender {} => info!("player {} surrenders", player.0),
        }
    }
}
