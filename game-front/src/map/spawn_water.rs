use crate::map::hex::{HexagonBase, TILE_SCALE};
use crate::map::hex::HexagonCoast;
use std::collections::HashMap;

use bevy::prelude::*;
use game_protocol::{Cell, CellTerrain};
use hexx::{EdgeDirection, Hex};

#[derive(Component)]
pub struct PlainInstance;


pub struct CoastChoice {
    pub tile: HexagonCoast,
    pub rotation_steps: u32, // 0..5, * 60°
}

pub fn water_neighbors(hex: Hex, cells: &HashMap<Hex, Cell>) -> [bool; 6] {
    let mut water = [true; 6];

    for (i, dir) in EdgeDirection::ALL_DIRECTIONS.into_iter().enumerate() {
        let neighbor = hex.neighbor(dir);
        let is_land = cells
            .get(&neighbor)
            .is_some_and(|cell| cell.terrain != CellTerrain::Water);

        water[i] = !is_land;
    }

    water
}

pub fn choose_coast(water: [bool; 6]) -> Option<CoastChoice> {
    let count = water.iter().filter(|&&is_water| is_water).count();

    if count == 0 {
        return Some(CoastChoice {
            tile: HexagonCoast::CoastE,
            rotation_steps: 0,
        });
    }

    if count == 6 {
        return None;
    }

    let start = (0..6).find(|&i| water[i] && !water[(i + 5) % 6])?;

    let mut len = 0;
    while len < 6 && water[(start + len) % 6] {
        len += 1;
    }

    if len != count {
        return None;
    }

    // shit thing because the mesh are not align in the same way
    let (tile, base_start) = match len {
        1 => (HexagonCoast::CoastA, 1),
        2 => (HexagonCoast::CoastB, 1),
        3 => (HexagonCoast::CoastC, 0),
        4 => (HexagonCoast::CoastD, 5),
        _ => return None,
    };
    let rotation_steps = (base_start + 6 - start) % 6;

    Some(CoastChoice {
        tile,
        rotation_steps: rotation_steps as u32,
    })
}

pub fn spawn_water(commands: &mut Commands, asset_server: &AssetServer, pos: Vec2, coast_choice: Option<CoastChoice>) -> Entity {
    let angle = 60_f32.to_radians();

    if let Some(choice) = coast_choice {
        let tile = choice.tile;
        let rotation = choice.rotation_steps;

        commands.spawn((
            PlainInstance,
            WorldAssetRoot(
                asset_server
                    .load(GltfAssetLabel::Scene(0).from_asset(tile.asset_path())),
            ),
            Transform::from_xyz(pos.x, 0.0, pos.y)
                .with_rotation(Quat::from_rotation_y((rotation as f32) * angle))
                .with_scale(Vec3::splat(TILE_SCALE)),
        )).id()
    }

    else {
        commands.spawn((
            PlainInstance,
            WorldAssetRoot(
                asset_server
                    .load(GltfAssetLabel::Scene(0).from_asset(HexagonBase::HexWater.asset_path())),
            ),
            Transform::from_xyz(pos.x, 0.0, pos.y).with_scale(Vec3::splat(TILE_SCALE)),
        )).id()
    }

}
