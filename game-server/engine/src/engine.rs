//! simulation of one game

use std::sync::Arc;

use bevy_ecs::{prelude::*, schedule::SingleThreadedExecutor};
use tracing::{warn};

use crate::card::CardDatabase;
use game_protocol::{Error, GameEvent, GameMsg};
use hexx::Vec2;
use crate::map::Map;
use crate::player::{Team, PlayerId, Player, Players};
use crate::Deck;
use crate::deployed::Occupancy;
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
        world.init_resource::<Occupancy>();

        let mut players = Vec::new();
        for (team, ids) in teams.iter().enumerate() {
            for &id in ids {
                // Check order
                debug_assert_eq!(id.0 as usize, players.len(), "PlayerIds must be in order");

                // Init player
                let player = Player {
                    team: Team(team as u8),
                    element: None,
                    invitations: Vec::new(),
                    alliances: Vec::new(),
                    // TODO: use the deck chosen by the player
                    deck: Deck { all_cards: Vec::new(), current_cards: Vec::new() },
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
    cards: Res<Cards>,
    mut occupancy: ResMut<Occupancy>,
    mut ecs_commands: Commands,
    mut query: Query<&mut Player>,
) {
    for GameCommand { player, msg } in pending.0.drain(..) {
        // Get player datas, plus the other player's for alliance commands
        let (mut datas, mut other_datas) = match get_datas(&players, &mut query, player, alliance_target(&msg)) {
            Ok(datas) => datas,
            Err(err) => {
                events.0.push(error_event(player, err));
                continue;
            }
        };

        if datas.element.is_none() && !matches!(msg, GameMsg::ChoseElement { .. }) {
            warn!("player must chose an element first");
            continue;
        }

        // Execute player command
        let result = match (msg, other_datas.as_deref_mut()) {
            (GameMsg::Surrender {}, _) => Ok(vec![]),
            (GameMsg::GetMap {}, _) => Ok(vec![(EventTarget::Player(player), commands::get_map(&map))]),
            (GameMsg::ChoseElement { element }, _) => Ok(vec![(EventTarget::All, commands::chose_element(player, &mut datas, element))]),
            (GameMsg::PlayCard { card, x, y }, _) => commands::play_card(player, &mut datas, card, Vec2::new(x, y), &cards.0, &map, &mut occupancy, &mut ecs_commands),

            (GameMsg::RequestAlliance { to_player }, Some(other)) => commands::request_alliance(player, &datas, PlayerId(to_player), other),
            (GameMsg::AcceptAlliance { from_player }, Some(other)) => commands::accept_alliance(player, &mut datas, PlayerId(from_player), other),
            (GameMsg::RejectAlliance { from_player }, Some(_)) => commands::reject_alliance(player, &mut datas, PlayerId(from_player)),
            (GameMsg::BreakAlliance { with_player }, Some(other)) => commands::break_alliance(player, &mut datas, PlayerId(with_player), other),
            (_, None) => unreachable!("alliance commands always get the other player datas"),
        };

        // Add responses to events queue
        match result {
            Ok(responses) => events.0.extend(responses.into_iter().map(|(target, event)| OutgoingEvent { target, event })),
            Err(err) => events.0.push(error_event(player, err)),
        }
    }
}

/// player targeted by an alliance command
fn alliance_target(msg: &GameMsg) -> Option<PlayerId> {
    match *msg {
        GameMsg::RequestAlliance { to_player: p }
        | GameMsg::AcceptAlliance { from_player: p }
        | GameMsg::RejectAlliance { from_player: p }
        | GameMsg::BreakAlliance { with_player: p } => Some(PlayerId(p)),
        _ => None,
    }
}

/// datas of `player`, plus the datas of `other` if given
fn get_datas<'a>(
    players: &Players,
    query: &'a mut Query<&mut Player>,
    player: PlayerId,
    other: Option<PlayerId>,
) -> Result<(Mut<'a, Player>, Option<Mut<'a, Player>>), Error> {
    let entity_of = |id: PlayerId| players.0.get(id.0 as usize).copied().ok_or(Error::UnknownPlayer(id.0));
    let entity = entity_of(player)?;

    let Some(other) = other else {
        let datas = query.get_mut(entity).map_err(|_| Error::UnknownPlayer(player.0))?;
        return Ok((datas, None));
    };

    if other == player {
        return Err(Error::TargetIsSelf);
    }
    let other_entity = entity_of(other)?;
    let [datas, other_datas] = query
        .get_many_mut([entity, other_entity])
        .map_err(|_| Error::UnknownPlayer(other.0))?;
    Ok((datas, Some(other_datas)))
}

fn error_event(player: PlayerId, err: Error) -> OutgoingEvent {
    OutgoingEvent {
        target: EventTarget::Player(player),
        event: GameEvent::Error { message: err.to_string() },
    }
}
