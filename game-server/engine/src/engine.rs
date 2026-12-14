//! simulation of one game

use std::{collections::{HashSet, HashMap}, sync::Arc, time::Instant};
use bevy_ecs::{prelude::*, schedule::SingleThreadedExecutor};
use hexx::Hex;

use crate::actions;
use crate::card::{Card, CardDatabase, Cards};
use crate::constants::{
    BASE_VISION_RADIUS, CHECK_EVENT_INTERVAL, ELIXIR_REGEN_INTERVAL, HAND_REGEN_INTERVAL, START_GAME_EVENTS_AT,
    STARTING_ELIXIR,
};
use crate::deck::Deck;
use crate::deployed::Occupancy;
use crate::exchange::{EventTarget, GameCommand, OutgoingEvent, PendingCommands, PendingEvents, PendingSnapshots};
use crate::map::Map;
use crate::player::{Names, Player, PlayerId, PlayerNames, PlayerStats, Players, Team};
use crate::systems::{
    ElixirBoostEnd, ElixirRegen, EventNoise, Every, GameClock, HandRefresh, LastEventCheck, ScheduledEvent,
    advance_clock, after, apply_commands, finish_card_upgrade, handle_events, move_units, random_event_noise,
    refresh_hand, regen_elixir, remove_expired_modifiers, update_vision,
};
use crate::territory::Territory;
use game_protocol::GameEvent;

pub struct Engine {
    world: World,
    schedule: Schedule,
}

fn init_world(cards: Arc<CardDatabase>) -> World {
    let start = Instant::now();
    let mut world = World::new();
    world.insert_resource(GameClock::new(start));
    world.init_resource::<PendingCommands>();
    world.insert_resource(Cards(cards));
    world.init_resource::<PendingEvents>();
    world.init_resource::<PendingSnapshots>();
    world.insert_resource(ScheduledEvent(None));
    world.init_resource::<ElixirBoostEnd>();
    world.insert_resource(ElixirRegen(Every::new(start, ELIXIR_REGEN_INTERVAL)));
    world.insert_resource(HandRefresh(Every::new(start, HAND_REGEN_INTERVAL)));
    world.insert_resource(LastEventCheck(start + START_GAME_EVENTS_AT - CHECK_EVENT_INTERVAL));
    world.insert_resource(EventNoise(random_event_noise()));
    world.init_resource::<Occupancy>();
    world.init_resource::<Territory>();

    world
}

/// cells each team sees at the start: around the bases of its players (base of player i = bases[i])
fn init_team_visions(teams: &[Vec<String>; 2], map: &Map) -> Vec<HashSet<Hex>> {
    let mut team_visions = Vec::new();
    let mut first_id = 0;
    for users in teams {
        let mut vision = HashSet::new();
        for id in first_id..first_id + users.len() {
            if let Some(&base) = map.bases.get(id) {
                vision.extend(map.cells_around(base, BASE_VISION_RADIUS));
            }
        }
        team_visions.push(vision);
        first_id += users.len();
    }

    team_visions
}

/// converts the card names chosen in the lobby into a Deck
fn build_deck(name: &str, decks: &HashMap<String, Vec<String>>, cards: &CardDatabase) -> Result<Deck, String> {
    let deck_cards: Vec<Card> = decks
        .get(name)
        .ok_or(format!("{name} has no deck"))?
        .iter()
        .map(|card| {
            cards
                .get_id_of(card)
                .and_then(|id| cards.get_card(id))
                .cloned()
                .ok_or(format!("unknown card {card}"))
        })
        .collect::<Result<_, _>>()?;

    Deck::new(deck_cards).map_err(|err| format!("{name}: {err}"))
}

fn init_players(
    world: &mut World,
    teams: &[Vec<String>; 2],
    team_visions: &[HashSet<Hex>],
    decks: &HashMap<String, Vec<String>>,
    cards: &CardDatabase,
) -> Result<(Vec<Entity>, Vec<String>), String> {
    let mut players = Vec::new();
    let mut names = Vec::new();
    for (team, users) in teams.iter().enumerate() {
        for name in users {
            let id = PlayerId(players.len() as u8);
            names.push(name.clone());

            // Init player
            let player = Player {
                id: id,
                name: name.clone(),
                team: Team(team as u8),
                element: None,
                invitations: Vec::new(),
                alliances: Vec::new(),
                elixir: STARTING_ELIXIR,
                stats: PlayerStats::default(),
                explored: team_visions[team].clone(),
                deck: build_deck(name, decks, cards)?,
            };

            // Send player hand, with the first tick events
            let start_hand = OutgoingEvent {
                target: EventTarget::Player(id),
                event: GameEvent::NewHand {
                    player: name.clone(),
                    cards: player.deck.get_hand_names(),
                },
            };
            world.resource_mut::<PendingEvents>().0.push(start_hand);

            // Save player
            players.push(world.spawn((id, player)).id());
        }
    }

    Ok((players, names))
}

impl Engine {
    /// teams are lists of player names, PlayerIds are given in order, team 0 first
    pub fn new(
        teams: &[Vec<String>; 2],
        decks: &HashMap<String, Vec<String>>,
        cards: Arc<CardDatabase>,
    ) -> Result<Self, String> {
        // Init world/map/players
        let mut world = init_world(Arc::clone(&cards));
        let nb_players = teams.iter().map(|users| users.len()).sum::<usize>() as u8;
        let map = Map::new(nb_players, teams[0].len() as u8)?;
        let team_visions = init_team_visions(teams, &map);
        let (players, names) = init_players(&mut world, teams, &team_visions, decks, &cards)?;

        // Add entities
        world.insert_resource(Players(players));
        world.insert_resource(Names(Arc::new(PlayerNames(names))));
        world.insert_resource(map);

        // Set automatic executed functions (= systems)
        let mut schedule = Schedule::default();
        schedule.set_executor(SingleThreadedExecutor::new());
        schedule.add_systems(
            (
                advance_clock,
                remove_expired_modifiers,
                regen_elixir,
                finish_card_upgrade,
                refresh_hand,
                apply_commands,
                handle_events.run_if(after(START_GAME_EVENTS_AT)),
                move_units,
                update_vision,
            ).chain()
        );

        Ok(Self { world, schedule })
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
        actions::generate_snapshot(player, &all, names, self.world.resource::<Map>())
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
                events.push(OutgoingEvent {
                    target: EventTarget::Player(player),
                    event: snapshot,
                });
            }
        }
        events
    }
}
