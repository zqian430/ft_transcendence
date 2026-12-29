//! the cells where the chosen card can be played

use std::collections::HashSet;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use game_protocol::CellTerrain;
use hexx::{Hex, HexLayout};

use crate::cards::{CardKind, kind_of};
use crate::game_state::{AppState, FrameSet};
use crate::map::current::CurrentMap;
use crate::map::marks::{Mark, lying_on};
use crate::selection::Selection;
use crate::units::deployed::{Deployed, Units};

/// same as BASE_TERRITORY_RADIUS in game-server, which does not send the territory yet
const TERRITORY_RADIUS: u32 = 2;
/// slightly smaller than a cell
const CELL_RADIUS: f32 = 0.92;
/// above ground so it does not flicker with the mouse highlight at 0.12
const CELL_HEIGHT: f32 = 0.14;
/// green, see-through: marks a cell the card can be played on
const CELL_COLOR: Color = Color::srgba(0.1, 0.85, 0.35, 0.5);

/// marks a cell highlighted as playable so it can be despawned later
#[derive(Component)]
struct PlayableCell;

/// the shared green cell shape, created once
#[derive(Resource)]
struct PlayableModel(Mark);

impl FromWorld for PlayableModel {
    fn from_world(world: &mut World) -> Self {
        PlayableModel(Mark::new(world, RegularPolygon::new(CELL_RADIUS, 6), CELL_COLOR))
    }
}

/// whether game-server would accept this card on this cell
fn can_play(
    kind: CardKind,
    hex: Hex,
    terrain: CellTerrain,
    home: Hex,
    buildings: &HashSet<Hex>,
) -> bool {
    // water can never be played on
    if terrain == CellTerrain::Water {
        return false;
    }
    // everything except an anywhere spell must be in the player's territory
    let in_territory = hex.unsigned_distance_to(home) <= TERRITORY_RADIUS;
    match kind {
        CardKind::Unit => in_territory,
        CardKind::Spell { anywhere, .. } => anywhere || in_territory,
        CardKind::Building => {
            in_territory
                && terrain != CellTerrain::Mountain
                && terrain != CellTerrain::Mud
                && !buildings.contains(&hex)
        }
    }
}

/// (re)draws the highlighted cells whenever the choice, the map or the units change
fn show_playable(
    mut commands: Commands,
    selection: Res<Selection>,
    map: Res<CurrentMap>,
    units: Res<Units>,
    deployed: Query<&Deployed>,
    model: Res<PlayableModel>,
    old: Query<Entity, With<PlayableCell>>,
) {
    if !selection.is_changed() && !map.is_changed() && !units.is_changed() {
        return;
    }
    // remove the old highlights before drawing the new ones
    for entity in old.iter() {
        commands.entity(entity).despawn();
    }
    let Selection::Card(name) = &*selection else {
        return;
    };
    let home = HexLayout::pointy().world_pos_to_hex(map.home);
    let buildings: HashSet<Hex> = deployed
        .iter()
        .filter(|deployed| !deployed.is_unit)
        .map(|deployed| HexLayout::pointy().world_pos_to_hex(deployed.position))
        .collect();
    let kind = kind_of(name);
    for (hex, cell) in map.cells.iter() {
        if can_play(kind, *hex, cell.terrain, home, &buildings) {
            let world = HexLayout::pointy().hex_to_world_pos(*hex);
            commands.spawn((
                DespawnOnExit(AppState::InGame),
                PlayableCell,
                NotShadowCaster,
                model.0.at(lying_on(world, CELL_HEIGHT)),
            ));
        }
    }
}

pub struct PlayablePlugin;

impl Plugin for PlayablePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayableModel>()
            .add_systems(Update, show_playable.in_set(FrameSet::Show));
    }
}
