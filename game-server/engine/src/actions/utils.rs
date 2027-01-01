use crate::player::{PlayerId, PlayerNames};

/// name of a player, empty string if the id is unknown.
pub(crate) fn get_player_name(players_names: &PlayerNames, id: PlayerId) -> String {
    players_names.name_of(id).unwrap_or_default().to_string()
}

/// converts a list of player ids into a list of names.
pub(crate) fn get_names_from_ids(players_names: &PlayerNames, ids: &[PlayerId]) -> Vec<String> {
    ids.iter()
        .map(|&id| get_player_name(players_names, id))
        .collect()
}
