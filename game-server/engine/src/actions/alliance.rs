use game_protocol::GameEvent;

use super::Responses;
use super::utils::get_player_name;
use crate::errors::Error;
use crate::map::Map;
use crate::vision::share_explored;
use crate::exchange::EventTarget;
use crate::player::{Player, PlayerId, PlayerNames};

pub fn request_alliance(
    names: &PlayerNames,
    player: PlayerId,
    datas: &Player,
    to_player: PlayerId,
    to_datas: &mut Player,
) -> Result<Responses, Error> {
    // Check player alliances/invitations
    if datas.alliances.contains(&to_player) {
        return Err(Error::PlayerAlreadyAlly(get_player_name(names, to_player)));
    }
    if to_datas.invitations.contains(&player) {
        return Err(Error::RequestAlreadySend(get_player_name(names, to_player)));
    }

    // Update datas
    to_datas.invitations.push(player);

    Ok(vec![(
        EventTarget::Player(to_player),
        GameEvent::AllianceRequest {
            from: get_player_name(names, player),
        },
    )])
}

pub fn accept_alliance(
    names: &PlayerNames,
    player: PlayerId,
    datas: &mut Player,
    from_player: PlayerId,
    from_datas: &mut Player,
    map: &Map,
) -> Result<Responses, Error> {
    // Check player alliances/invitations
    if datas.alliances.contains(&from_player) {
        return Err(Error::PlayerAlreadyAlly(get_player_name(
            names,
            from_player,
        )));
    }
    if !datas.invitations.contains(&from_player) {
        return Err(Error::RequestNotSend(get_player_name(names, from_player)));
    }

    // Update datas
    datas.invitations.retain(|&p| p != from_player);
    datas.alliances.push(from_player);
    from_datas.alliances.push(player);

    let mut responses = vec![(
        EventTarget::Player(from_player),
        GameEvent::AllianceAccepted {
            with: get_player_name(names, player),
        },
    )];

    responses.extend(share_explored(map, player, datas, from_datas));
    responses.extend(share_explored(map, from_player, from_datas, datas));

    Ok(responses)
}

pub fn reject_alliance(
    names: &PlayerNames,
    player: PlayerId,
    datas: &mut Player,
    from_player: PlayerId,
) -> Result<Responses, Error> {
    // Check player alliances/invitations
    if datas.alliances.contains(&from_player) {
        return Err(Error::PlayerAlreadyAlly(get_player_name(
            names,
            from_player,
        )));
    }
    if !datas.invitations.contains(&from_player) {
        return Err(Error::RequestNotSend(get_player_name(names, from_player)));
    }

    // Update datas
    datas.invitations.retain(|&p| p != from_player);

    Ok(vec![(
        EventTarget::Player(from_player),
        GameEvent::AllianceRejected {
            with: get_player_name(names, player),
        },
    )])
}

pub fn break_alliance(
    names: &PlayerNames,
    player: PlayerId,
    datas: &mut Player,
    with_player: PlayerId,
    with_datas: &mut Player,
) -> Result<Responses, Error> {
    // Check player alliances
    if !datas.alliances.contains(&with_player) {
        return Err(Error::PlayerIsNotAlly(get_player_name(names, with_player)));
    }

    // Update datas
    datas.alliances.retain(|&p| p != with_player);
    with_datas.alliances.retain(|&p| p != player);

    Ok(vec![(
        EventTarget::Player(with_player),
        GameEvent::AllianceBroke {
            from: get_player_name(names, player),
        },
    )])
}
