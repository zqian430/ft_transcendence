
use bevy_ecs::prelude::{Mut, Query};
use game_protocol::GameEvent;
use crate::{player::Players, Player, PlayerId, EventTarget};

fn get_player_datas<'a>(
    players: &Players,
    query: &'a mut Query<&mut Player>,
    player: PlayerId,
) -> Result<Mut<'a, Player>, String> {
    // Check player is valid
    let Some(&entity) = players.0.get(player.0 as usize) else {
        return Err(format!("command from unknown player {}", player.0));
    };

    // Get player datas
    query
        .get_mut(entity)
        .map_err(|_| format!("player entity {:?} missing Player component", entity))
}

pub fn request_alliance(players: &Players, query: &mut Query<&mut Player>, player: PlayerId, to_player: PlayerId) -> Vec<(EventTarget, GameEvent)> {
    let mut res: Vec<(EventTarget, GameEvent)> = Vec::new();

    // Check player datas exist
    let player_raw_datas = get_player_datas(players, query, player);
    if let Err(err) = player_raw_datas {
        res.push((EventTarget::Player(player), GameEvent::Error { message: err }));
        return res;
    };

    // Check player alliances
    let player_datas = player_raw_datas.unwrap();
    if player_datas.alliances.contains(&player) {
        res.push((EventTarget::Player(player), GameEvent::Error { message: String::from("player is already an ally") }));
        return res;
    }

    // Check to_player datas exist
    let to_player_raw_datas = get_player_datas(players, query, to_player);
    if let Err(err) = to_player_raw_datas {
        res.push((EventTarget::Player(player), GameEvent::Error { message: err }));
        return res;
    };
    let mut to_player_datas = to_player_raw_datas.unwrap();

    // Check to_player invitations
    if to_player_datas.invitations.contains(&player) {
        res.push((EventTarget::Player(player), GameEvent::Error { message: String::from("alliance request already send to player") }));
        return res;
    }

    // Add request in to_player invitations
    to_player_datas.invitations.push(player);

    // Notify to_player
    res.push((EventTarget::Player(to_player), GameEvent::AllianceRequest { from: player.0 }));
    
    res
}
