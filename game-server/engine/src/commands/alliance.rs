use game_protocol::{Error, GameEvent};

use super::Responses;
use crate::{EventTarget, Player, PlayerId};

pub fn request_alliance(player: PlayerId, datas: &Player, to_player: PlayerId, to_datas: &mut Player) -> Result<Responses, Error> {
    // Check player alliances/invitations
    if datas.alliances.contains(&to_player) {
        return Err(Error::PlayerAlreadyAlly(to_player.0));
    }
    if to_datas.invitations.contains(&player) {
        return Err(Error::RequestAlreadySend(to_player.0));
    }

    // Update datas
    to_datas.invitations.push(player);

    Ok(vec![(EventTarget::Player(to_player), GameEvent::AllianceRequest { from: player.0 })])
}

pub fn accept_alliance(player: PlayerId, datas: &mut Player, from_player: PlayerId, from_datas: &mut Player) -> Result<Responses, Error> {
    // Check player alliances/invitations
    if datas.alliances.contains(&from_player) {
        return Err(Error::PlayerAlreadyAlly(from_player.0));
    }
    if !datas.invitations.contains(&from_player) {
        return Err(Error::RequestNotSend(from_player.0));
    }

    // Update datas
    datas.invitations.retain(|&p| p != from_player);
    datas.alliances.push(from_player);
    from_datas.alliances.push(player);

    Ok(vec![(EventTarget::Player(from_player), GameEvent::AllianceAccepted { with: player.0 })])
}

pub fn reject_alliance(player: PlayerId, datas: &mut Player, from_player: PlayerId) -> Result<Responses, Error> {
    // Check player alliances/invitations
    if datas.alliances.contains(&from_player) {
        return Err(Error::PlayerAlreadyAlly(from_player.0));
    }
    if !datas.invitations.contains(&from_player) {
        return Err(Error::RequestNotSend(from_player.0));
    }

    // Update datas
    datas.invitations.retain(|&p| p != from_player);

    Ok(vec![(EventTarget::Player(from_player), GameEvent::AllianceRejected { with: player.0 })])
}

pub fn break_alliance(player: PlayerId, datas: &mut Player, with_player: PlayerId, with_datas: &mut Player) -> Result<Responses, Error> {
    // Check player alliances
    if !datas.alliances.contains(&with_player) {
        return Err(Error::PlayerIsNotAlly(with_player.0));
    }

    // Update datas
    datas.alliances.retain(|&p| p != with_player);
    with_datas.alliances.retain(|&p| p != player);

    Ok(vec![(EventTarget::Player(with_player), GameEvent::AllianceBroke { from: player.0 })])
}
