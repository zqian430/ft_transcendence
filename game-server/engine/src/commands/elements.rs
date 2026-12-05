
use game_protocol::{Element, GameEvent};
use crate::{Player, PlayerId};

pub fn chose_element(player_id: PlayerId, player: &mut Player, element: Element) -> GameEvent {
    player.element = Some(element);
    GameEvent::ElementChosen {
        player: player_id.0,
        element,
    }
}
