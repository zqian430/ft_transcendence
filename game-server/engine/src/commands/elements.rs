
use game_protocol::Element;
use crate::Player;

pub fn chose_element(player: &mut Player, element: Element) {
    player.element = Some(element);
}
