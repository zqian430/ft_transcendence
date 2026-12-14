//! what each player has seen of the map

use game_protocol::GameEvent;
use hexx::Hex;

use crate::exchange::EventTarget;
use crate::map::Map;
use crate::player::{Player, PlayerId};

/// gives to receiver the cells explored by giver
pub(crate) fn share_explored(
    map: &Map,
    receiver_id: PlayerId,
    receiver: &mut Player,
    giver: &Player,
) -> Option<(EventTarget, GameEvent)> {
    let new_cells: Vec<Hex> = giver
        .explored
        .difference(&receiver.explored)
        .copied()
        .collect();
    receiver.explored.extend(&new_cells);

    // dont send anything in those cases
    if new_cells.is_empty() || receiver.element.is_none() {
        return None;
    }
    Some((
        EventTarget::Player(receiver_id),
        cells_revealed(map, &new_cells),
    ))
}

/// event sent to a player who just discovered new cells
pub(crate) fn cells_revealed(map: &Map, new_cells: &[Hex]) -> GameEvent {
    GameEvent::CellsRevealed {
        cells: new_cells
            .iter()
            .filter_map(|&cell| map.get_cell(cell).map(|info| (cell, info.clone())))
            .collect(),
        bases: map
            .bases
            .iter()
            .filter(|base| new_cells.contains(base))
            .copied()
            .collect(),
    }
}
