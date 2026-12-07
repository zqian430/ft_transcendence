//! simulation of one game

use std::{sync::Arc, time::Instant};

use bevy_ecs::{prelude::*, schedule::SingleThreadedExecutor};
use tracing::{warn};

use crate::card::CardDatabase;
use game_protocol::{GameEvent, GameMsg};
use crate::map::Map;
use crate::player::{Team, PlayerId, Player, Players, PlayerNames, Names};
use crate::Deck;
use crate::deployed::Occupancy;
use crate::commands;
use crate::constants::{ELIXIR_REGEN_AMOUNT, ELIXIR_REGEN_INTERVAL, MAX_ELIXIR, STARTING_ELIXIR};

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
struct PendingCommands(Vec<GameCommand>);

/// events produced during the current tick
#[derive(Resource, Default)]
struct PendingEvents(Vec<OutgoingEvent>);

/// players who must receive a snapshot at the end of the tick
#[derive(Resource, Default)]
struct PendingSnapshots(Vec<PlayerId>);

#[derive(Resource, Default)]
struct Tick(u64);

/// when the elixir was last regenerated
#[derive(Resource)]
struct LastElixirRegen(Instant);

/// cards shared by every game
#[derive(Resource)]
pub struct Cards(pub Arc<CardDatabase>);

pub struct Engine {
    world: World,
    schedule: Schedule,
}

impl Engine {
    /// teams are lists of player names, PlayerIds are given in order, team 0 first
    pub fn new(teams: &[Vec<String>; 2], cards: Arc<CardDatabase>) -> Self {
        let mut world = World::new();
        world.init_resource::<Tick>();
        world.init_resource::<PendingCommands>();
        world.insert_resource(Cards(cards));
        world.init_resource::<PendingEvents>();
        world.init_resource::<PendingSnapshots>();
        world.insert_resource(LastElixirRegen(Instant::now()));
        world.init_resource::<Occupancy>();

        let mut players = Vec::new();
        let mut names = Vec::new();
        for (team, users) in teams.iter().enumerate() {
            for name in users {
                let id = PlayerId(players.len() as u8);
                names.push(name.clone());

                // Init player
                let player = Player {
                    team: Team(team as u8),
                    element: None,
                    invitations: Vec::new(),
                    alliances: Vec::new(),
                    elixir: STARTING_ELIXIR,
                    deck: Deck::new(vec![]),
                };

                // Save player
                players.push(world.spawn((id, player)).id());
            }
        }
        let nb_players = players.len() as u8;
        world.insert_resource(Players(players));
        world.insert_resource(Names(Arc::new(PlayerNames(names))));
        world.insert_resource(Map::new(48, 48, nb_players));

        let mut schedule = Schedule::default();
        schedule.set_executor(SingleThreadedExecutor::new());
        schedule.add_systems((advance_tick, regen_elixir, apply_commands).chain());

        Self { world, schedule }
    }

    ///return every player name in this game
    pub fn player_names(&self) -> Arc<PlayerNames> {
        Arc::clone(&self.world.resource::<Names>().0)
    }

    /// everything this player must know when he gets in the game
    pub fn get_snapshot(&self, player: PlayerId) -> Option<GameEvent> {
        let all: Vec<&Player> = self
            .world
            .resource::<Players>()
            .0
            .iter()
            .filter_map(|&entity| self.world.get::<Player>(entity))
            .collect();
        let names = &self.world.resource::<Names>().0;
        commands::generate_snapshot(player, &all, names, self.world.resource::<Map>())
    }

    /// add this command to the pending commands
    pub fn push_command(&mut self, cmd: GameCommand) {
        self.world.resource_mut::<PendingCommands>().0.push(cmd);
    }

    /// simulate one tick and drain all events produced during it
    pub fn tick(&mut self) -> Vec<OutgoingEvent> {
        self.schedule.run(&mut self.world);
        self.world.clear_trackers();
        let snapshot_players = std::mem::take(&mut self.world.resource_mut::<PendingSnapshots>().0);
        let mut events = std::mem::take(&mut self.world.resource_mut::<PendingEvents>().0);
        // after the other events, so the snapshot sees the state of the end of the tick
        for player in snapshot_players {
            if let Some(snapshot) = self.get_snapshot(player) {
                events.push(OutgoingEvent { target: EventTarget::Player(player), event: snapshot });
            }
        }
        events
    }
}

fn advance_tick(mut tick: ResMut<Tick>) {
    tick.0 += 1;
}

/// gives elixir to player every ELIXIR_REGEN_INTERVAL
fn regen_elixir(mut last_regen: ResMut<LastElixirRegen>, mut query: Query<&mut Player>) {
    let current_time = Instant::now();
    while current_time.duration_since(last_regen.0) >= ELIXIR_REGEN_INTERVAL {
        last_regen.0 += ELIXIR_REGEN_INTERVAL;
        for mut player in &mut query {
            player.elixir = player.elixir.saturating_add(ELIXIR_REGEN_AMOUNT).min(MAX_ELIXIR);
        }
    }
}

fn apply_commands(
    mut pending: ResMut<PendingCommands>,
    mut events: ResMut<PendingEvents>,
    mut snapshots: ResMut<PendingSnapshots>,
    players: Res<Players>,
    names: Res<Names>,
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

        let chose_element = matches!(msg, GameMsg::ChoseElement { .. });

        // Execute player command and get response
        let responses = match msg {
            GameMsg::Surrender {} => vec![],
            GameMsg::ChoseElement { element } => vec![(EventTarget::All, commands::chose_element(&names.0, player, &mut datas, element))],
            GameMsg::RequestAlliance { to_player } => commands::request_alliance(&players, &names.0, &mut query, player, &to_player),
            GameMsg::AcceptAlliance { from_player } => commands::accept_alliance(&players, &names.0, &mut query, player, &from_player),
            GameMsg::RejectAlliance { from_player } => commands::reject_alliance(&players, &names.0, &mut query, player, &from_player),
            GameMsg::BreakAlliance { with_player } => commands::break_alliance(&players, &names.0, &mut query, player, &with_player),
        };

        for (target, event) in responses {
            events.0.push(OutgoingEvent { target: target, event: event });
        }

        // send a snapshot if he chose an element
        if chose_element {
            snapshots.0.push(player);
        }
    }
}
