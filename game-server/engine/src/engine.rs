//! simulation of one game

use std::sync::Arc;

use bevy_ecs::{prelude::*, schedule::SingleThreadedExecutor};
use tracing::{info, warn};

use crate::card::CardDatabase;
use game_protocol::{GameEvent, GameMsg};
use crate::map::Map;
use crate::player::{Team, PlayerId, Player};
use crate::commands;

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

///index = playerId
#[derive(Resource)]
struct Players(Vec<Entity>);

/// commands waiting for the next tick
#[derive(Resource, Default)]
struct PendingCommands(Vec<GameCommand>);

/// events produced during the current tick
#[derive(Resource, Default)]
struct PendingEvents(Vec<OutgoingEvent>);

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
        world.init_resource::<PendingEvents>();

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
        let nb_players = players.len() as u8;
        world.insert_resource(Players(players));
        world.insert_resource(Map::new(48, 48, nb_players));

        let mut schedule = Schedule::default();
        schedule.set_executor(SingleThreadedExecutor::new());
        schedule.add_systems((advance_tick, apply_commands).chain());

        Self { world, schedule }
    }

    /// add this command to the pending commands
    pub fn push_command(&mut self, cmd: GameCommand) {
        self.world.resource_mut::<PendingCommands>().0.push(cmd);
    }

    /// simulate one tick and drain all events produced during it
    pub fn tick(&mut self) -> Vec<OutgoingEvent> {
        self.schedule.run(&mut self.world);
        self.world.clear_trackers();
        std::mem::take(&mut self.world.resource_mut::<PendingEvents>().0)
    }
}

fn advance_tick(mut tick: ResMut<Tick>) {
    tick.0 += 1;
}

fn apply_commands(
    mut pending: ResMut<PendingCommands>,
    mut events: ResMut<PendingEvents>,
    players: Res<Players>,
    map: Res<Map>,
    mut query: Query<&mut Player>,
) {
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
            GameMsg::GetMap {} => events.0.push(OutgoingEvent {
                target: EventTarget::Player(player),
                event: commands::get_map(&map),
            }),
            GameMsg::ChoseElement { element } => events.0.push(OutgoingEvent {
                target: EventTarget::All,
                event: commands::chose_element(player, &mut datas, element),
            }),
        }
    }
}
