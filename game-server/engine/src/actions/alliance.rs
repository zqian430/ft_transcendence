use game_protocol::GameEvent;

use super::Responses;
use super::utils::get_player_name;
use crate::errors::Error;
use crate::exchange::EventTarget;
use crate::map::Map;
use crate::player::{Player, PlayerId, PlayerNames, Team};
use crate::vision::share_explored;

/// enemies `player` still has among the players in game, once allied with `new_ally` if given:
/// players of another team who are not his allies
pub fn enemies_left(
    player: &Player,
    new_ally: Option<PlayerId>,
    alive: &[(PlayerId, Team)],
) -> usize {
    alive
        .iter()
        .filter(|(id, team)| {
            *id != player.id
                && *team != player.team
                && Some(*id) != new_ally
                && !player.alliances.contains(id)
        })
        .count()
}

/// true if both players keep at least one enemy once allied
pub fn can_ally(a: &Player, b: &Player, alive: &[(PlayerId, Team)]) -> bool {
    enemies_left(a, Some(b.id), alive) > 0 && enemies_left(b, Some(a.id), alive) > 0
}

pub fn request_alliance(
    names: &PlayerNames,
    player: PlayerId,
    datas: &Player,
    to_player: PlayerId,
    to_datas: &mut Player,
    alive: &[(PlayerId, Team)],
) -> Result<Responses, Error> {
    // Check player alliances/invitations
    if to_datas.eliminated {
        return Err(Error::TargetEliminated(get_player_name(names, to_player)));
    }
    if datas.alliances.contains(&to_player) {
        return Err(Error::PlayerAlreadyAlly(get_player_name(names, to_player)));
    }
    if to_datas.invitations.contains(&player) {
        return Err(Error::RequestAlreadySend(get_player_name(names, to_player)));
    }
    if !can_ally(datas, to_datas, alive) {
        return Err(Error::NoOpponentLeft(get_player_name(names, to_player)));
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
    alive: &[(PlayerId, Team)],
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
    if !can_ally(datas, from_datas, alive) {
        return Err(Error::NoOpponentLeft(get_player_name(names, from_player)));
    }

    // Update datas, the invitation he may have sent back is done too
    datas.invitations.retain(|&p| p != from_player);
    from_datas.invitations.retain(|&p| p != player);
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
