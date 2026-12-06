use crate::{PlayerId, PlayerNames};

/// name of a player, empty string if the id is unknown.
pub(crate) fn get_player_name(players_names: &PlayerNames, id: PlayerId) -> String {
    players_names.name_of(id).unwrap_or_default().to_string()
}

