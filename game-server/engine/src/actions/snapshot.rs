use std::time::Instant;

use hexx::Hex;

use super::utils::{get_names_from_ids, get_player_name};
use crate::constants::GAME_DURATION;
use crate::map::Map;
use crate::player::{Player, PlayerId, PlayerNames};
use crate::resource_points::ResourcePoints;
use crate::systems::GameClock;
use game_protocol::{
    CardUpgradeState, CardUpgradesState, EntityState, GameEvent, PassiveTree, PassiveUpgradeState,
    PassivesState, PlayerState, ProductionBoost,
};

/// seconds left before `ends_at`, rounded up
fn remaining_secs(ends_at: Instant, now: Instant) -> u16 {
    ends_at.saturating_duration_since(now).as_secs_f32().ceil() as u16
}

fn card_upgrades_state(player: &Player, now: Instant) -> CardUpgradesState {
    let deck = &player.deck;
    CardUpgradesState {
        unlocked: deck.upgrade_unlocked,
        levels: deck
            .all_cards
            .iter()
            .map(|card| (card.name.clone(), deck.get_card_level(&card.name)))
            .collect(),
        in_progress: deck
            .upgrade_in_progress
            .as_ref()
            .map(|(card, ends_at)| CardUpgradeState {
                card: card.clone(),
                level: deck.get_card_level(card) + 1,
                remaining_secs: remaining_secs(*ends_at, now),
            }),
    }
}

fn passives_state(player: &Player, tree: &PassiveTree, now: Instant) -> PassivesState {
    PassivesState {
        tree: tree.clone(),
        unlocked: player.passives.unlocked,
        completed: player.passives.completed.clone(),
        in_progress: player.passives.in_progress.as_ref().map(|(node, ends_at)| {
            PassiveUpgradeState {
                node: node.clone(),
                remaining_secs: remaining_secs(*ends_at, now),
            }
        }),
    }
}

/// holder of each resource point the player sees right now
fn visible_points(
    points: &ResourcePoints,
    names: &PlayerNames,
    player: &Player,
) -> Vec<(Hex, String)> {
    let cells: Vec<Hex> = player.visible.iter().copied().collect();
    points
        .owners_in(&cells)
        .map(|(cell, owner)| (cell, get_player_name(names, owner)))
        .collect()
}

/// the temporary modifiers of his carbs production
fn production_boosts(player: &Player, now: Instant) -> Vec<ProductionBoost> {
    player
        .stats
        .temporary_carbs_multipliers()
        .map(|(multiplier, ends_at)| ProductionBoost {
            multiplier,
            remaining_secs: remaining_secs(ends_at, now),
        })
        .collect()
}

/// everything this player must know about the game.
pub fn generate_snapshot(
    player: PlayerId,
    players: &[&Player],
    players_names: &PlayerNames,
    map: &Map,
    points: &ResourcePoints,
    entities: Vec<EntityState>,
    passive_tree: &PassiveTree,
    clock: &GameClock,
) -> Option<GameEvent> {
    let player_data = players.get(player.0 as usize)?;
    let mut teammates = Vec::new();
    let mut opponents = Vec::new();
    for (id, other) in players.iter().enumerate() {
        if id == player.0 as usize {
            continue;
        }
        let state = PlayerState {
            name: get_player_name(players_names, PlayerId(id as u8)),
            element: other.element,
            eliminated: other.eliminated,
        };
        if other.team == player_data.team {
            teammates.push(state);
        } else {
            opponents.push(state);
        }
    }

    Some(GameEvent::Snapshot {
        remaining_secs: remaining_secs(clock.start + GAME_DURATION, clock.now),
        element: player_data.element,
        carbs: player_data.convert_carbs_for_client(),
        max_carbs: player_data.max_carbs(),
        carbs_per_sec: player_data.carbs_per_sec,
        production_boosts: production_boosts(player_data, clock.now),
        hand: player_data.deck.get_hand_names(),
        hand_costs: player_data.hand_costs(),
        teammates,
        opponents,
        invitations: get_names_from_ids(players_names, &player_data.invitations),
        alliances: get_names_from_ids(players_names, &player_data.alliances),
        // the map is hidden until the player chose an element, then only explored cells are sent
        map: player_data
            .element
            .map(|_| map.to_protocol(&player_data.explored)),
        visible: match player_data.element {
            Some(_) => player_data.visible.iter().copied().collect(),
            None => Vec::new(),
        },
        resource_owners: visible_points(points, players_names, player_data),
        entities,
        card_upgrades: card_upgrades_state(player_data, clock.now),
        passives: passives_state(player_data, passive_tree, clock.now),
        eliminated: player_data.eliminated,
    })
}
