//! simulation of one game

use std::sync::Arc;

use bevy_ecs::{prelude::*, schedule::SingleThreadedExecutor};
use tracing::{info, warn};

use game_protocol::GameMsg;
use crate::card::CardDatabase;
use crate::player::{Team, PlayerId, Player};
use crate::commands;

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
                // Check order
                debug_assert_eq!(id.0 as usize, players.len(), "PlayerIds must be in order");

                // Init player
                let player = Player {
                    team: Team(team as u8),
                    element: None,
                };

                // Save player
                players.push(world.spawn((id, player)).id());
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

fn apply_commands(mut pending: ResMut<PendingCommands>, players: Res<Players>, mut query: Query<&mut Player>) {
    for GameCommand { player, msg } in pending.0.drain(..) {
        // Check player is valid
        let Some(&entity) = players.0.get(player.0 as usize) else {
            warn!("command from unknown player {}", player.0);
            continue;
        };

        // Get player datas
        let Ok(mut datas) = query.get_mut(entity) else {
            warn!("player entity {:?} missing Player component", entity);
            continue;
        };

        if datas.element.is_none() && !matches!(msg, GameMsg::ChoseElement { .. }) {
            warn!("player must chose an element first");
            continue
        }

        // Execute player command
        match msg {
            GameMsg::Surrender {} => info!("player {} surrenders", player.0),
            GameMsg::GetMap {} => commands::get_map(),
            GameMsg::ChoseElement { element } => commands::chose_element(&mut datas, element),
        }
    }
}
