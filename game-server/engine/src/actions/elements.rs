use super::utils::get_player_name;
use crate::player::{Player, PlayerId, PlayerNames};
use game_protocol::{Element, GameEvent};

pub fn chose_element(
    names: &PlayerNames,
    player_id: PlayerId,
    player: &mut Player,
    element: Element,
) -> GameEvent {
    player.element = Some(element);
    GameEvent::ElementChosen {
        player: get_player_name(names, player_id),
        element,
    }
}
