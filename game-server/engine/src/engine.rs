//! simulation of one game

use bevy_ecs::{prelude::*, schedule::SingleThreadedExecutor, world::CommandQueue};
use hexx::Hex;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::Instant,
};

use crate::actions;
use crate::cards::{
    Base, Buffs, Card, CardDatabase, CardRef, Cards, Deck, Health, Occupancy, Owner, Position,
};
use crate::constants::{
    BASE_CARD, BASE_TERRITORY_RADIUS, BASE_VISION_RADIUS, CARBS_REGEN_INTERVAL,
    CHECK_EVENT_INTERVAL, HAND_REGEN_INTERVAL, START_GAME_EVENTS_AT, STARTING_CARBS,
    VISION_REFRESH_INTERVAL,
};

use crate::exchange::{
    EventTarget, GameCommand, OutgoingEvent, PendingCommands, PendingEvents, PendingSnapshots,
};
use crate::map::Map;
use crate::passives::Passives;
use crate::player::{
    Names, PassiveProgress, Player, PlayerId, PlayerNames, PlayerStats, Players, Team,
};
use crate::resource_points::ResourcePoints;
use crate::systems::{
    CarbsBoostEnd, CarbsRegen, EventNoise, Every, GameClock, HandRefresh, KnownEntities,
    LastEventCheck, PendingSpells, PlayersToEliminate, ScheduledEvent, VisionRefresh,
    advance_clock, after, apply_commands, apply_spells, attack, eliminate_players, end_game_on_timeout,
    engage, entity_state, finish_card_upgrade, finish_passive_upgrade, handle_events, move_units,
    random_event_noise, refresh_hand, regen_carbs, remove_dead, remove_expired_buffs,
    remove_expired_modifiers, sync_entities, update_resource_points, update_vision,
};
use crate::territory::Territory;
use crate::vision::TemporaryVisions;
use game_protocol::{GameEvent, PassiveTree};

pub struct Engine {
    world: World,
    schedule: Schedule,
}

fn init_world(cards: Arc<CardDatabase>, passive_tree: Arc<PassiveTree>) -> World {
    let start = Instant::now();
    let mut world = World::new();
    world.insert_resource(GameClock::new(start));
    world.init_resource::<PendingCommands>();
    world.insert_resource(Cards(cards));
    world.insert_resource(Passives(passive_tree));
    world.init_resource::<PendingEvents>();
    world.init_resource::<PendingSnapshots>();
    world.insert_resource(ScheduledEvent(None));
    world.init_resource::<CarbsBoostEnd>();
    world.insert_resource(CarbsRegen(Every::new(start, CARBS_REGEN_INTERVAL)));
    world.insert_resource(HandRefresh(Every::new(start, HAND_REGEN_INTERVAL)));
    world.insert_resource(LastEventCheck(
        start + START_GAME_EVENTS_AT - CHECK_EVENT_INTERVAL,
    ));
    world.insert_resource(EventNoise(random_event_noise()));
    world.init_resource::<Occupancy>();
    world.init_resource::<KnownEntities>();
    world.init_resource::<PendingSpells>();
    world.init_resource::<PlayersToEliminate>();
    world.init_resource::<TemporaryVisions>();
    world.init_resource::<ResourcePoints>();
    world.insert_resource(VisionRefresh(Every::new(start, VISION_REFRESH_INTERVAL)));

    world
}

/// cells each team sees at the start: around the bases of its players (base of player i = bases[i])
fn init_team_visions(teams: &[Vec<String>], map: &Map) -> Vec<HashSet<Hex>> {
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

/// every player starts with the cells around his base (base of player i = bases[i])
fn init_territory(nb_players: u8, map: &Map) -> Territory {
    let mut territory = Territory::default();
    for id in 0..nb_players {
        if let Some(&base) = map.bases.get(id as usize) {
            for cell in map.cells_around(base, BASE_TERRITORY_RADIUS) {
                territory.claim(cell, PlayerId(id));
            }
        }
    }
    territory
}

/// deploys the base of every player (base of player i = bases[i]), a building of the private card BASE_CARD
fn init_bases(
    world: &mut World,
    map: &Map,
    cards: &CardDatabase,
    nb_players: u8,
) -> Result<(), String> {
    let card_id = cards
        .get_id_of(BASE_CARD)
        .ok_or(format!("private card {BASE_CARD:?} not found"))?;
    let card = cards
        .get_card(card_id)
        .ok_or(format!("private card {BASE_CARD:?} not found"))?
        .clone();

    world.resource_scope(|world, mut occupancy: Mut<Occupancy>| {
        let mut queue = CommandQueue::default();
        let mut commands = Commands::new(&mut queue, world);
        for id in 0..nb_players {
            let Some(&hex) = map.bases.get(id as usize) else {
                continue;
            };
            let pos = Position::at_center(hex);
            if let Some(entity) =
                occupancy.deploy(&mut commands, map, Some(PlayerId(id)), card_id, &card, pos)
            {
                commands.entity(entity).insert(Base);
            }
        }
        queue.apply(world);
    });
    Ok(())
}

/// converts the card names chosen in the lobby into a Deck
fn build_deck(
    name: &str,
    decks: &HashMap<String, Vec<String>>,
    cards: &CardDatabase,
) -> Result<Deck, String> {
    let deck_cards: Vec<Card> = decks
        .get(name)
        .ok_or(format!("{name} has no deck"))?
        .iter()
        .map(|card| {
            // private cards cannot be in a deck
            cards
                .get_public_id_of(card)
                .and_then(|id| cards.get_card(id))
                .cloned()
                .ok_or(format!("unknown card {card}"))
        })
        .collect::<Result<_, _>>()?;

    Deck::new(deck_cards).map_err(|err| format!("{name}: {err}"))
}

fn init_players(
    world: &mut World,
    teams: &[Vec<String>],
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
                carbs: STARTING_CARBS,
                stats: PlayerStats::default(),
                carbs_per_sec: 0.0,
                passives: PassiveProgress::default(),
                explored: team_visions[team].clone(),
                visible: HashSet::new(),
                eliminated: false,
                deck: build_deck(name, decks, cards)?,
            };

            // Send player hand, with the first tick events
            let start_hand = OutgoingEvent {
                target: EventTarget::Player(id),
                event: player.new_hand_event(),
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
        teams: &[Vec<String>],
        decks: &HashMap<String, Vec<String>>,
        cards: Arc<CardDatabase>,
        passive_tree: Arc<PassiveTree>,
    ) -> Result<Self, String> {
        // Init world/map/players
        let mut world = init_world(Arc::clone(&cards), passive_tree);
        let nb_players = teams.iter().map(|users| users.len()).sum::<usize>() as u8;
        let map = Map::new(nb_players, teams[0].len() as u8)?;
        let team_visions = init_team_visions(teams, &map);
        world.insert_resource(init_territory(nb_players, &map));
        let (players, names) = init_players(&mut world, teams, &team_visions, decks, &cards)?;
        init_bases(&mut world, &map, &cards, nb_players)?;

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
                remove_expired_buffs,
                regen_carbs,
                finish_card_upgrade,
                finish_passive_upgrade,
                refresh_hand,
                apply_commands,
                handle_events.run_if(after(START_GAME_EVENTS_AT)),
                apply_spells,
                engage,
                attack,
                remove_dead,
                end_game_on_timeout,
                eliminate_players,
                move_units,
                update_resource_points,
                update_vision,
                sync_entities,
            )
                .chain(),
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
        let cards = &self.world.resource::<Cards>().0;
        let clock = self.world.resource::<GameClock>();
        let now = clock.now;

        // the entities the player already knows: the next updates will be about them
        let entities = self
            .world
            .resource::<KnownEntities>()
            .of(player)
            .filter_map(|entity| {
                let pos = self.world.get::<Position>(entity)?;
                let health = self.world.get::<Health>(entity)?;
                let buffs = self.world.get::<Buffs>(entity)?;
                let card = self.world.get::<CardRef>(entity)?;
                let owner = self.world.get::<Owner>(entity);
                Some(entity_state(
                    entity, pos, health, buffs, card, owner, cards, names, now,
                ))
            })
            .collect();
        let passive_tree = &self.world.resource::<Passives>().0;
        actions::generate_snapshot(
            player,
            &all,
            names,
            self.world.resource::<Map>(),
            self.world.resource::<ResourcePoints>(),
            entities,
            passive_tree,
            clock,
        )
    }

    /// true if the player lost or surrendered and only watches the game
    pub fn is_eliminated(&self, player: PlayerId) -> bool {
        let players = &self.world.resource::<Players>().0;
        players
            .get(player.0 as usize)
            .and_then(|&entity| self.world.get::<Player>(entity))
            .is_some_and(|player| player.eliminated)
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
