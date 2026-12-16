//! random special events: announced, then executed EVENT_WARNING_DELAY later

use std::time::{Duration, Instant};

use bevy_ecs::prelude::*;
use game_protocol::{GameEvent, SpecialGameEvent, SpecialGameEventKind};
use hexx::hex;
use tracing::warn;

use super::carbs::CarbsBoostEnd;
use super::clock::GameClock;
use crate::cards::{CardDatabase, Cards, Health, Occupancy, Position};
use crate::constants::{CARBS_BOOST_DURATION, GAME_DURATION, HAND_SIZE};
use crate::constants::{
    CHECK_EVENT_INTERVAL, EVENT_PREVENT_NOISE_SECS, EVENT_PROBA, EVENT_WARNING_DELAY,
};
use crate::exchange::{EventTarget, OutgoingEvent, PendingEvents};
use crate::map::Map;
use crate::player::Player;

/// event announced to the players, executed at the given Instant
#[derive(Resource, Default)]
pub struct ScheduledEvent(pub Option<(SpecialGameEventKind, Instant)>);

/// when the events were last checked
#[derive(Resource)]
pub struct LastEventCheck(pub Instant);

/// random delay added to the next event check
#[derive(Resource)]
pub struct EventNoise(pub Duration);

/// random delay added to CHECK_EVENT_INTERVAL, so events are not predictable
pub(crate) fn random_event_noise() -> Duration {
    Duration::from_secs(rand::random_range(0..=EVENT_PREVENT_NOISE_SECS as u64))
}

/// check game events every CHECK_EVENT_INTERVAL
#[allow(clippy::too_many_arguments)]
pub(crate) fn handle_events(
    mut events: ResMut<PendingEvents>,
    mut scheduled: ResMut<ScheduledEvent>,
    mut last_check: ResMut<LastEventCheck>,
    mut noise: ResMut<EventNoise>,
    mut players: Query<&mut Player>,
    cards: Res<Cards>,
    map: Res<Map>,
    mut occupancy: ResMut<Occupancy>,
    mut commands: Commands,
    clock: Res<GameClock>,
    mut boost_end: ResMut<CarbsBoostEnd>,
    mut healths: Query<&mut Health>,
) {
    let current_time = clock.now;
    // Execute events after preventing all players
    if let Some((kind, at)) = scheduled.0 {
        if current_time >= at {
            scheduled.0 = None;
            let new_events = match kind {
                SpecialGameEventKind::RobberGoblin => {
                    event_robber_goblin(&cards.0, &map, &mut occupancy, &mut commands)
                }
                SpecialGameEventKind::PicoloDeleteCard => event_picolo_delete_card(&mut players),
                SpecialGameEventKind::CarbsBoost => event_carbs_boost(&clock, &mut boost_end),
                SpecialGameEventKind::Nuke => event_nuke(&mut healths),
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

        let kind = match rand::random_range(0..4) {
            0 => SpecialGameEventKind::RobberGoblin,
            1 => SpecialGameEventKind::PicoloDeleteCard,
            2 => SpecialGameEventKind::Nuke,
            _ => SpecialGameEventKind::CarbsBoost,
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

const ROBBER_GOBLIN_CARD: &str = "Robber Goblin";

/// deploy a neutral robber goblin (no owner, no cost) in the middle of the map
pub fn event_robber_goblin(
    cards: &CardDatabase,
    map: &Map,
    occupancy: &mut Occupancy,
    commands: &mut Commands,
) -> Vec<(EventTarget, GameEvent)> {
    // Center of the map
    let (width, height) = map.get_dimensions();
    let center = Position::at_center(hex(width as i32 / 2, height as i32 / 2));

    // Play robber goblin card
    match cards
        .get_id_of(ROBBER_GOBLIN_CARD)
        .and_then(|id| cards.get_card(id).map(|c| (id, c)))
    {
        Some((card_id, card_datas)) => {
            occupancy.deploy(commands, map, None, card_id, card_datas, center);
        }
        None => warn!("robber goblin event: card {ROBBER_GOBLIN_CARD:?} not found"),
    }

    // Notify players
    vec![(
        EventTarget::All,
        GameEvent::SpecialGameEvent(SpecialGameEvent::RobberGoblin),
    )]
}

pub fn event_picolo_delete_card(
    player_datas: &mut Query<&mut Player>,
) -> Vec<(EventTarget, GameEvent)> {
    let mut new_events = Vec::new();

    // Chose the number of card to use
    let nb_cards = rand::random_range(1..=HAND_SIZE / 2);
    new_events.push((
        EventTarget::All,
        GameEvent::SpecialGameEvent(SpecialGameEvent::PicoloDeleteCard(nb_cards as u8)),
    ));

    // Delete nb_cards for each players
    for mut datas in player_datas.iter_mut() {
        let mut card_to_use = Vec::new();

        // Get cards to use
        let mut hand = datas.deck.hand().to_vec();
        if hand.len() <= nb_cards {
            // Not enough cards == use all of them
            card_to_use.extend(hand);
        } else {
            // Add nb_cards random cards to use
            for _ in 0..nb_cards {
                let index = rand::random_range(0..hand.len());
                card_to_use.push(hand.remove(index));
            }
        }

        // Use cards
        for card in card_to_use.iter() {
            datas.deck.cycle(card.name.clone());
        }

        // Notify player
        new_events.push((EventTarget::Player(datas.id), datas.new_hand_event()));
    }

    new_events
}

pub fn event_carbs_boost(
    clock: &GameClock,
    boost_end: &mut CarbsBoostEnd,
) -> Vec<(EventTarget, GameEvent)> {
    let remaining = GAME_DURATION.saturating_sub(clock.elapsed());
    let boost_duration = CARBS_BOOST_DURATION.min(remaining);

    boost_end.0 = Some(clock.now + boost_duration);

    vec![(
        EventTarget::All,
        GameEvent::SpecialGameEvent(SpecialGameEvent::CarbsBoost(boost_duration.as_secs() as u8)),
    )]
}

/// halves the health of every unit and building (bases included), rounded up so it kills nothing
pub fn event_nuke(healths: &mut Query<&mut Health>) -> Vec<(EventTarget, GameEvent)> {
    for mut health in healths.iter_mut() {
        health.0 -= health.0 / 2;
    }

    vec![(
        EventTarget::All,
        GameEvent::SpecialGameEvent(SpecialGameEvent::Nuke),
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_ecs::system::RunSystemOnce;

    #[test]
    fn nuke_halves_every_health_without_killing() {
        let mut world = World::new();
        let entities: Vec<Entity> = [1000, 51, 1]
            .into_iter()
            .map(|health| world.spawn(Health(health)).id())
            .collect();

        let events = world
            .run_system_once(|mut healths: Query<&mut Health>| event_nuke(&mut healths))
            .unwrap();

        let healths: Vec<u32> = entities
            .iter()
            .map(|&entity| world.get::<Health>(entity).unwrap().0)
            .collect();
        assert_eq!(healths, [500, 26, 1]);
        assert!(matches!(
            events.as_slice(),
            [(
                EventTarget::All,
                GameEvent::SpecialGameEvent(SpecialGameEvent::Nuke)
            )]
        ));
    }
}
