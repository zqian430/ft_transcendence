//! what each player has seen of the map, three states for each cell:
//! - visible: the cell and what stands on it (own or friendly territory, around friendly units and buildings,
//!   temporary visions)
//! - explored: seen before, only its terrain is shown
//! - unknown: nothing is sent

use std::time::{Duration, Instant};

use bevy_ecs::prelude::Resource;
use game_protocol::GameEvent;
use hexx::Hex;

use crate::exchange::EventTarget;
use crate::map::Map;
use crate::player::{Player, PlayerId};

/// part of the map revealed by a temporary vision
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisionArea {
    /// every cell at most `radius` cells away from `center`
    Zone { center: Hex, radius: u32 },
    /// the whole map
    WholeMap,
}

/// vision given to `player` (shared with his teammates and allies) until `expires_at`
#[derive(Debug, Clone)]
pub struct TemporaryVision {
    pub player: PlayerId,
    pub area: VisionArea,
    pub expires_at: Instant,
}

/// temporary visions in progress (reveal spells, attacks...), removed when they expire
#[derive(Resource, Debug, Default)]
pub struct TemporaryVisions(pub Vec<TemporaryVision>);

impl TemporaryVisions {
    /// `player` sees the cells at most `radius` cells away from `center` during `duration`
    pub fn reveal_zone(
        &mut self,
        player: PlayerId,
        center: Hex,
        radius: u32,
        now: Instant,
        duration: Duration,
    ) {
        self.reveal(player, VisionArea::Zone { center, radius }, now + duration);
    }

    /// `player` sees the whole map during `duration`
    pub fn reveal_map(&mut self, player: PlayerId, now: Instant, duration: Duration) {
        self.reveal(player, VisionArea::WholeMap, now + duration);
    }

    /// the same vision given again (ex: a unit hitting the same cell) is extended instead of added
    fn reveal(&mut self, player: PlayerId, area: VisionArea, expires_at: Instant) {
        match self
            .0
            .iter_mut()
            .find(|vision| vision.player == player && vision.area == area)
        {
            Some(vision) => vision.expires_at = vision.expires_at.max(expires_at),
            None => self.0.push(TemporaryVision {
                player,
                area,
                expires_at,
            }),
        }
    }

    /// removes the visions that are over
    pub fn remove_expired(&mut self, now: Instant) {
        self.0.retain(|vision| now < vision.expires_at);
    }
}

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
