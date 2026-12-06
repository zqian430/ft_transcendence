
use bevy_ecs::prelude::{Mut, Query};
use game_protocol::{GameEvent, Error};
use crate::{player::Players, Player, PlayerId, PlayerNames, EventTarget};
use super::utils::get_player_name;

fn unknown_player(player: PlayerId, name: &str) -> Vec<(EventTarget, GameEvent)> {
    let message = format!("{}", Error::UnknownPlayer(name.to_string()));
    vec![(EventTarget::Player(player), GameEvent::Error { message })]
}

fn get_players_datas<'a>(
    players: &Players,
    names: &PlayerNames,
    query: &'a mut Query<&mut Player>,
    player: PlayerId,
    other: PlayerId,
) -> Result<(Mut<'a, Player>, Mut<'a, Player>), Error> {
    // Check player is valid
    let Some(&entity) = players.0.get(player.0 as usize) else {
        return Err(Error::UnknownPlayer(get_player_name(names, player)));
    };

    // Check other is valid
    let Some(&other_entity) = players.0.get(other.0 as usize) else {
        return Err(Error::UnknownPlayer(get_player_name(names, other)));
    };

    // Get both datas at once
    let [p1, p2] = query
        .get_many_mut([entity, other_entity])
        .map_err(|_| Error::SameEntity(entity, other_entity))?;

    Ok((p1, p2))
}

pub fn request_alliance(players: &Players, names: &PlayerNames, query: &mut Query<&mut Player>, player: PlayerId, to_player_name: &str) -> Vec<(EventTarget, GameEvent)> {
    let Some(to_player) = names.id_of(to_player_name) else {
        return unknown_player(player, to_player_name);
    };
    let mut res: Vec<(EventTarget, GameEvent)> = Vec::new();

    // Check player exist
    let datas_res = get_players_datas(players, names, query, player,to_player);
    if let Err(err) = datas_res {
        res.push((EventTarget::Player(player), GameEvent::Error { message: format!("{}", err) }));
        return res;
    };

    // Get players datas
    let datas = datas_res.unwrap();
    let player_datas = datas.0;
    let mut to_player_datas = datas.1;

    // Check player alliances/invitations
    if player_datas.alliances.contains(&to_player) {
        res.push((EventTarget::Player(player), GameEvent::Error { message: format!("{}", Error::PlayerAlreadyAlly(to_player_name.to_string())) }));
        return res;
    } else if to_player_datas.invitations.contains(&player) {
        res.push((EventTarget::Player(player), GameEvent::Error { message: format!("{}", Error::RequestAlreadySend(to_player_name.to_string())) }));
        return res;
    }

    // Update datas
    to_player_datas.invitations.push(player);
    res.push((EventTarget::Player(to_player), GameEvent::AllianceRequest { from: get_player_name(names, player) }));
    
    res
}

pub fn accept_alliance(players: &Players, names: &PlayerNames, query: &mut Query<&mut Player>, player: PlayerId, from_player_name: &str) -> Vec<(EventTarget, GameEvent)> {
    let Some(from_player) = names.id_of(from_player_name) else {
        return unknown_player(player, from_player_name);
    };
    let mut res: Vec<(EventTarget, GameEvent)> = Vec::new();

    // Check player exist
    let datas_res = get_players_datas(players, names, query, player,from_player);
    if let Err(err) = datas_res {
        res.push((EventTarget::Player(player), GameEvent::Error { message: format!("{}", err) }));
        return res;
    };

    // Get players datas
    let datas = datas_res.unwrap();
    let mut player_datas = datas.0;
    let mut from_player_datas = datas.1;

    // Check player alliances/invitations
    if player_datas.alliances.contains(&from_player) {
        res.push((EventTarget::Player(player), GameEvent::Error { message: format!("{}", Error::PlayerAlreadyAlly(from_player_name.to_string())) }));
        return res;
    } else if !player_datas.invitations.contains(&from_player) {
        res.push((EventTarget::Player(player), GameEvent::Error { message: format!("{}", Error::RequestNotSend(from_player_name.to_string())) }));
        return res;
    }

    // Update datas
    player_datas.invitations.retain(|&p| p != from_player);
    player_datas.alliances.push(from_player);
    from_player_datas.alliances.push(player);
    res.push((EventTarget::Player(from_player), GameEvent::AllianceAccepted { with: get_player_name(names, player) }));
    
    res
}

pub fn reject_alliance(players: &Players, names: &PlayerNames, query: &mut Query<&mut Player>, player: PlayerId, from_player_name: &str) -> Vec<(EventTarget, GameEvent)> {
    let Some(from_player) = names.id_of(from_player_name) else {
        return unknown_player(player, from_player_name);
    };
    let mut res: Vec<(EventTarget, GameEvent)> = Vec::new();

    // Check player exist
    let datas_res = get_players_datas(players, names, query, player,from_player);
    if let Err(err) = datas_res {
        res.push((EventTarget::Player(player), GameEvent::Error { message: format!("{}", err) }));
        return res;
    };

    // Get players datas
    let datas = datas_res.unwrap();
    let mut player_datas = datas.0;

    // Check player alliances/invitations
    if player_datas.alliances.contains(&from_player) {
        res.push((EventTarget::Player(player), GameEvent::Error { message: format!("{}", Error::PlayerAlreadyAlly(from_player_name.to_string())) }));
        return res;
    } else if !player_datas.invitations.contains(&from_player) {
        res.push((EventTarget::Player(player), GameEvent::Error { message: format!("{}", Error::RequestNotSend(from_player_name.to_string())) }));
        return res;
    }

    // Update datas
    player_datas.invitations.retain(|&p| p != from_player);
    res.push((EventTarget::Player(from_player), GameEvent::AllianceRejected { with: get_player_name(names, player) }));
    
    res
}

pub fn break_alliance(players: &Players, names: &PlayerNames, query: &mut Query<&mut Player>, player: PlayerId, from_player_name: &str) -> Vec<(EventTarget, GameEvent)> {
    let Some(from_player) = names.id_of(from_player_name) else {
        return unknown_player(player, from_player_name);
    };
    let mut res: Vec<(EventTarget, GameEvent)> = Vec::new();

    // Check player exist
    let datas_res = get_players_datas(players, names, query, player,from_player);
    if let Err(err) = datas_res {
        res.push((EventTarget::Player(player), GameEvent::Error { message: format!("{}", err) }));
        return res;
    };

    // Get players datas
    let datas = datas_res.unwrap();
    let mut player_datas = datas.0;
    let mut from_player_datas = datas.1;

    // Check player alliances/invitations
    if !player_datas.alliances.contains(&from_player) {
        res.push((EventTarget::Player(player), GameEvent::Error { message: format!("{}", Error::PlayerIsNotAlly(from_player_name.to_string())) }));
        return res;
    }

    // Update datas
    player_datas.alliances.retain(|&p| p != from_player);
    from_player_datas.alliances.retain(|&p| p != player);
    res.push((EventTarget::Player(from_player), GameEvent::AllianceBroke { from: get_player_name(names, player) }));
    
    res
}