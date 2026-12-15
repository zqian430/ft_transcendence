use super::utils::{get_names_from_ids, get_player_name};
use crate::map::Map;
use crate::player::{Player, PlayerId, PlayerNames};
use game_protocol::{EntityState, GameEvent, PlayerState};

/// everything this player must know about the game.
pub fn generate_snapshot(
    player: PlayerId,
    players: &[&Player],
    players_names: &PlayerNames,
    map: &Map,
    entities: Vec<EntityState>,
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
        };
        if other.team == player_data.team {
            teammates.push(state);
        } else {
            opponents.push(state);
        }
    }

    Some(GameEvent::Snapshot {
        element: player_data.element,
        elixir: player_data.elixir,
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
        entities,
    })
}
