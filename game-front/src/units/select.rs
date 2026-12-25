use bevy::prelude::*;
use game_protocol::{ClientMsg, GameMsg, Target, UpdateCardTarget};
use hexx::HexLayout;

use crate::mouse::MapClick;
use crate::network::ToServer;
use crate::selection::Selection;
use crate::units::models::Side;
use crate::units::deployed::{Deployed, Units};

// flat ring drawn under the unit the player currently controls
const RING_COLOR: Color = Color::srgb(1.0, 0.85, 0.2);
// the hexagon radius is 1, so the ring is a thin flat torus around the unit
const RING_INNER: f32 = 0.4;
const RING_OUTER: f32 = 0.5;
const RING_HEIGHT: f32 = 0.1;

/// a flat ring shown under the selected unit so the player sees what is selected
#[derive(Component)]
pub struct SelectionRing;

/// click on one of your units, then on a cell or an enemy to send it there
pub fn select_unit(
    mut clicks: MessageReader<MapClick>,
    units: Query<&Deployed>,
    mut selection: ResMut<Selection>,
    mut orders: MessageWriter<ToServer>,
) {
    let layout = HexLayout::pointy();

    for MapClick(hex) in clicks.read() {
        let on_cell = |unit: &&Deployed| layout.world_pos_to_hex(unit.position) == *hex;
        let mine = units.iter().filter(on_cell).find(|unit| unit.is_unit && unit.side == Side::Mine);
        let enemy = units.iter().filter(on_cell).find(|unit| unit.side == Side::Opponent);

        match (selection.clone(), mine) {
            // this click plays the card
            (Selection::Card(_), _) => {}
            // a second click on the same unit
            (Selection::Unit(id), Some(unit)) if unit.id == id => *selection = Selection::Nothing,
            (_, Some(unit)) => *selection = Selection::Unit(unit.id),
            // the unit stays selected: the player can send it again
            (Selection::Unit(id), None) => {
                let target = match enemy {
                    Some(enemy) => Target::Entity { id: enemy.id },
                    None => {
                        let center = layout.hex_to_world_pos(*hex);
                        Target::Cell { x: center.x, y: center.y }
                    }
                };
                orders.write(ToServer(ClientMsg::Game(GameMsg::UpdateCardsTargets {
                    updates: vec![UpdateCardTarget { id, target }],
                })));
            }
            (Selection::Nothing, None) => {}
        }
    }
}

/// a flat ring under the selected unit, child of its entity so that it follows it
pub fn show_selected_unit(
    mut commands: Commands,
    mut selection: ResMut<Selection>,
    units: Res<Units>,
    ring: Query<(Entity, &ChildOf), With<SelectionRing>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let wanted = match *selection {
        Selection::Unit(id) => units.entities.get(&id).copied(),
        _ => None,
    };
    // the selected unit is dead or out of sight
    if wanted.is_none() && matches!(*selection, Selection::Unit(_)) {
        *selection = Selection::Nothing;
    }

    let old = ring.iter().next();
    if old.map(|(_, parent)| parent.0) == wanted {
        return;
    }
    if let Some((old_ring, _)) = old {
        commands.entity(old_ring).despawn();
    }
    if let Some(unit) = wanted {
        commands.entity(unit).with_child((
            SelectionRing,
            Mesh3d(meshes.add(Torus::new(RING_INNER, RING_OUTER))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: RING_COLOR,
                unlit: true,
                ..default()
            })),
            Transform::from_xyz(0.0, RING_HEIGHT, 0.0),
        ));
    }
}
