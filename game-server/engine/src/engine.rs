//! simulation of one game

use std::{collections::{HashSet, HashMap}, sync::Arc, time::{Instant, Duration}};
use bevy_ecs::{prelude::*, schedule::SingleThreadedExecutor};
use tracing::warn;
use hexx::{Hex, Vec2};

use crate::Deck;
use crate::card::{Card, CardDatabase};
use crate::commands;
use crate::constants::{
    ELIXIR_REGEN_AMOUNT, ELIXIR_REGEN_INTERVAL, MAX_ELIXIR, STARTING_ELIXIR,
    HAND_REGEN_INTERVAL, START_GAME_EVENTS_AT, CHECK_EVENT_INTERVAL, EVENT_PROBA,
    BASE_VISION_RADIUS, ELIXIR_BOOST_COEFF,
    EVENT_PREVENT_NOISE_SECS, EVENT_WARNING_DELAY
};
use crate::deployed::Occupancy;
use crate::map::Map;
use crate::player::{Names, Player, PlayerId, PlayerNames, PlayerStats, Players, Team};
use crate::engine_struct::*;
use crate::errors::Error;
use crate::vision;
use game_protocol::{GameEvent, GameMsg, SpecialGameEventKind};
use crate::events::{event_robber_goblin, event_picolo_delete_card, event_elixir_boost};

pub struct Engine {
    world: World,
    schedule: Schedule,
}

fn after(delay: Duration) -> impl FnMut(Res<GameStart>) -> bool + Clone {
    move |start: Res<GameStart>| start.0.elapsed() >= delay
}

fn random_event_noise() -> Duration {
    Duration::from_secs(rand::random_range(0..=EVENT_PREVENT_NOISE_SECS as u64))
}

fn init_world(cards: Arc<CardDatabase>) -> World {
    let mut world = World::new();
    world.init_resource::<Tick>();
    world.init_resource::<PendingCommands>();
    world.insert_resource(Cards(cards));
    world.init_resource::<PendingEvents>();
    world.init_resource::<PendingSnapshots>();
    world.insert_resource(GameStart(Instant::now()));
    world.insert_resource(ScheduledEvent(None));
    world.init_resource::<ElixirBoostEnd>();
    world.insert_resource(LastElixirRegen(Instant::now()));
    world.insert_resource(LastHandRefresh(Instant::now()));
    world.insert_resource(LastEventCheck(Instant::now() + START_GAME_EVENTS_AT - CHECK_EVENT_INTERVAL));
    world.insert_resource(EventNoise(random_event_noise()));
    world.init_resource::<Occupancy>();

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
                advance_tick,
                remove_expired_modifiers,
                regen_elixir,
                finish_card_upgrade,
                refresh_hand,
                apply_commands,
                handle_events.run_if(after(START_GAME_EVENTS_AT)),
                vision::update_vision,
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
                events.push(OutgoingEvent {
                    target: EventTarget::Player(player),
                    event: snapshot,
                });
            }
        }
        events
    }
}

fn advance_tick(mut tick: ResMut<Tick>) {
    tick.0 += 1;
}

/// removes the temporary stat modifiers that are over
fn remove_expired_modifiers(mut query: Query<&mut Player>) {
    let current_time = Instant::now();
    for mut player in &mut query {
        player.stats.remove_expired(current_time);
    }
}

/// gives elixir to player every ELIXIR_REGEN_INTERVAL, amount scaled by the player elixir multiplier
fn regen_elixir(
    mut last_regen: ResMut<LastElixirRegen>,
    boost_end: Res<ElixirBoostEnd>,
    mut query: Query<&mut Player>,
) {
    let current_time = Instant::now();

    // Faster regen during an elixir boost
    let boosted = boost_end.0.is_some_and(|end| current_time < end);
    let interval = if boosted {
        ELIXIR_REGEN_INTERVAL.div_f64(ELIXIR_BOOST_COEFF)
    } else {
        ELIXIR_REGEN_INTERVAL
    };

    while current_time.duration_since(last_regen.0) >= interval {
        last_regen.0 += interval;
        for mut player in &mut query {
            // rounded up when the multiplier gives a non integer amount
            let amount = (ELIXIR_REGEN_AMOUNT as f32 * player.stats.elixir_multiplier()).ceil() as u32;
            player.elixir = player
                .elixir
                .saturating_add(amount)
                .min(MAX_ELIXIR);
        }
    }
}

/// ends the card upgrades whose time is over, and sends the new stats of the card
fn finish_card_upgrade(mut events: ResMut<PendingEvents>, mut query: Query<&mut Player>) {
    let current_time = Instant::now();
    for mut player in &mut query {
        let finished = player
            .deck
            .upgrade_in_progress
            .as_ref()
            .is_some_and(|(_, ends_at)| current_time >= *ends_at);
        if !finished {
            continue;
        }
        let Some((card, _)) = player.deck.upgrade_in_progress.take() else {
            continue;
        };

        let level = player.deck.level_up_card(&card);
        let Some(boosted) = player.deck.boosted_card(&card) else {
            continue;
        };
        events.0.push(OutgoingEvent {
            target: EventTarget::Player(player.id),
            event: GameEvent::CardUpgraded {
                card,
                level,
                card_info: boosted.card_type,
            },
        });
    }
}

/// gives new hand to player every HAND_REGEN_INTERVAL
fn refresh_hand(mut events: ResMut<PendingEvents>, mut last_regen: ResMut<LastHandRefresh>, mut query: Query<&mut Player>) {
    let current_time = Instant::now();
    while current_time.duration_since(last_regen.0) >= HAND_REGEN_INTERVAL {
        last_regen.0 += HAND_REGEN_INTERVAL;
        for mut player in &mut query {
            player.deck.refresh();

            // Notify player
            let target = EventTarget::Player(player.id);
            let event = GameEvent::NewHand { player: player.name.clone(), cards: player.deck.get_hand_names() };

            events.0.push(OutgoingEvent { target, event });
        }
    }
}

fn apply_commands(
    mut pending: ResMut<PendingCommands>,
    mut events: ResMut<PendingEvents>,
    mut snapshots: ResMut<PendingSnapshots>,
    players: Res<Players>,
    names: Res<Names>,
    map: Res<Map>,
    cards: Res<Cards>,
    mut occupancy: ResMut<Occupancy>,
    mut ecs_commands: Commands,
    mut query: Query<&mut Player>,
) {
    for GameCommand { player, msg } in pending.0.drain(..) {
        // Get player datas, plus the other player's for alliance commands
        let (mut datas, other) = match get_datas(
            &players,
            &names.0,
            &mut query,
            player,
            alliance_target(&msg),
        ) {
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

        let chose_element = matches!(msg, GameMsg::ChoseElement { .. });

        // Execute player command and get response
        let result = match (msg, other) {
            (GameMsg::Surrender {}, _) => Ok(vec![]),
            (GameMsg::ChoseElement { element }, _) => {
                // Check Element is not already chosen
                if datas.element.is_some() {
                    Err(Error::ElementAlreadyChose)

                } else {
                    // Set player Element
                    Ok(vec![(
                        EventTarget::All,
                        commands::chose_element(&names.0, player, &mut datas, element),
                    )])
                }
            },
            (GameMsg::PlayCard { card, x, y }, _) => commands::play_card(
                player,
                &mut datas,
                card,
                Vec2::new(x, y),
                &cards.0,
                &map,
                &mut occupancy,
                &mut ecs_commands,
                &names.0,
            ),
            (GameMsg::UnlockCardUpgrade {}, _) => commands::unlock_card_upgrade(player, &mut datas),
            (GameMsg::UpgradeCard { card }, _) => commands::upgrade_card(player, &mut datas, card),

            (GameMsg::RequestAlliance { .. }, Some((other, mut other_datas))) => {
                commands::request_alliance(&names.0, player, &datas, other, &mut other_datas)
            }
            (GameMsg::AcceptAlliance { .. }, Some((other, mut other_datas))) => {
                commands::accept_alliance(
                    &names.0,
                    player,
                    &mut datas,
                    other,
                    &mut other_datas,
                    &map,
                )
            }
            (GameMsg::RejectAlliance { .. }, Some((other, _))) => {
                commands::reject_alliance(&names.0, player, &mut datas, other)
            }
            (GameMsg::BreakAlliance { .. }, Some((other, mut other_datas))) => {
                commands::break_alliance(&names.0, player, &mut datas, other, &mut other_datas)
            }
            (_, None) => unreachable!("alliance commands always get the other player datas"),
        };

        // Add responses to events queue
        match result {
            Ok(responses) => events.0.extend(
                responses
                    .into_iter()
                    .map(|(target, event)| OutgoingEvent { target, event }),
            ),
            Err(err) => events.0.push(error_event(player, err)),
        }

        // send a snapshot if he chose an element
        if chose_element {
            snapshots.0.push(player);
        }
    }
}

/// check game events every CHECK_EVENT_INTERVAL
fn handle_events(
    mut events: ResMut<PendingEvents>,
    mut scheduled: ResMut<ScheduledEvent>,
    mut last_check: ResMut<LastEventCheck>,
    mut noise: ResMut<EventNoise>,
    mut players: Query<&mut Player>,
    cards: Res<Cards>,
    map: Res<Map>,
    mut occupancy: ResMut<Occupancy>,
    mut ecs_commands: Commands,
    game_start: Res<GameStart>,
    mut boost_end: ResMut<ElixirBoostEnd>,
) {
    let current_time = Instant::now();
    // Execute events after preventing all players
    if let Some((kind, at)) = scheduled.0 {
        if current_time >= at {
            scheduled.0 = None;
            let new_events = match kind {
                SpecialGameEventKind::RobberGoblin => event_robber_goblin(&cards.0, &map, &mut occupancy, &mut ecs_commands),
                SpecialGameEventKind::PicoloDeleteCard => event_picolo_delete_card(&mut players),
                SpecialGameEventKind::ElixirBoost => event_elixir_boost(game_start.0.elapsed(), &mut boost_end),
            };
            for (target, event) in new_events {
                events.0.push(OutgoingEvent { target, event });
            }
        }
    }

    // Detect new events
    while current_time.duration_since(last_check.0) >= CHECK_EVENT_INTERVAL + noise.0 {
        last_check.0 += CHECK_EVENT_INTERVAL;
        noise.0 = random_event_noise();

        // Skip if event already planned or invalid proba
        let proba = rand::random_range(0.0..=1.0);
        if scheduled.0.is_some() || proba > EVENT_PROBA {
            continue;
        }

        let kind = match rand::random_range(0..3) {
            0 => SpecialGameEventKind::RobberGoblin,
            1 => SpecialGameEventKind::PicoloDeleteCard,
            _ => SpecialGameEventKind::ElixirBoost,
        };
        scheduled.0 = Some((kind, current_time + EVENT_WARNING_DELAY));

        // Prevent players
        events.0.push(OutgoingEvent {
            target: EventTarget::All,
            event: GameEvent::SpecialGameEventIncoming {
                event: kind,
                in_secs: EVENT_WARNING_DELAY.as_secs() as u8,
            },
        });
    }
}

/// name of the player targeted by an alliance command
fn alliance_target(msg: &GameMsg) -> Option<&str> {
    match msg {
        GameMsg::RequestAlliance { to_player: name }
        | GameMsg::AcceptAlliance { from_player: name }
        | GameMsg::RejectAlliance { from_player: name }
        | GameMsg::BreakAlliance { with_player: name } => Some(name),
        _ => None,
    }
}

/// datas of `player`, plus the id and datas of the player named `other` if given
fn get_datas<'a>(
    players: &Players,
    names: &PlayerNames,
    query: &'a mut Query<&mut Player>,
    player: PlayerId,
    other: Option<&str>,
) -> Result<(Mut<'a, Player>, Option<(PlayerId, Mut<'a, Player>)>), Error> {
    let unknown =
        |id: PlayerId| Error::UnknownPlayer(names.name_of(id).unwrap_or_default().to_string());
    let entity_of = |id: PlayerId| {
        players
            .0
            .get(id.0 as usize)
            .copied()
            .ok_or_else(|| unknown(id))
    };
    let entity = entity_of(player)?;

    let Some(other_name) = other else {
        let datas = query.get_mut(entity).map_err(|_| unknown(player))?;
        return Ok((datas, None));
    };

    let other = names
        .id_of(other_name)
        .ok_or_else(|| Error::UnknownPlayer(other_name.to_string()))?;
    if other == player {
        return Err(Error::TargetIsSelf);
    }
    let other_entity = entity_of(other)?;
    let [datas, other_datas] = query
        .get_many_mut([entity, other_entity])
        .map_err(|_| unknown(other))?;
    Ok((datas, Some((other, other_datas))))
}

fn error_event(player: PlayerId, err: Error) -> OutgoingEvent {
    OutgoingEvent {
        target: EventTarget::Player(player),
        event: GameEvent::Error {
            message: err.to_string(),
        },
    }
}
