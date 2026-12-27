use bevy::prelude::*;
use game_protocol::{ClientMsg, EntityId, GameMsg, Target, UpdateCardTarget};
use hexx::HexLayout;

use crate::camera::ortho_cam::OrthoCam;
use crate::mouse::MapClick;
use crate::network::ToServer;
use crate::selection::Selection;
use crate::units::deployed::{Deployed, OtherPlayers, Units};
use crate::units::models::Side;
use crate::units::target::Targets;

// flat ring drawn under the unit the player currently controls
const RING_COLOR: Color = Color::srgb(1.0, 0.85, 0.2);
// the hexagon radius is 1, so the ring is a thin flat torus around the unit
const RING_INNER: f32 = 0.4;
const RING_OUTER: f32 = 0.5;
const RING_HEIGHT: f32 = 0.1;

// two clicks within this many seconds count as a double click
const DOUBLE_CLICK_SECS: f32 = 0.4;

/// a flat ring shown under the selected unit so the player sees what is selected
#[derive(Component)]
pub struct SelectionRing;

/// mesh and material for the selection ring, created once and shared by all rings
#[derive(Resource)]
pub struct SelectionRingModel {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

impl FromWorld for SelectionRingModel {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let mesh = meshes.add(Torus::new(RING_INNER, RING_OUTER));
        drop(meshes);

        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let material = materials.add(StandardMaterial {
            base_color: RING_COLOR,
            unlit: true,
            ..default()
        });
        drop(materials);

        SelectionRingModel {
            mesh,
            material,
        }
    }
}

/// true when the world position is visible inside the camera's viewport
fn is_on_screen(camera: &Camera, camera_transform: &GlobalTransform, position: Vec3) -> bool {
    let Ok(point) = camera.world_to_viewport(camera_transform, position) else {
        return false;
    };
    let Some(size) = camera.logical_viewport_size() else {
        return false;
    };
    point.x >= 0.0 && point.x <= size.x && point.y >= 0.0 && point.y <= size.y
}

/// select one unit or, with a double click, all the player's units on the screen,
/// then give them orders together
pub fn select_unit(
    mut clicks: MessageReader<MapClick>,
    time: Res<Time<Real>>,
    camera: Single<(&Camera, &GlobalTransform), With<OrthoCam>>,
    units: Query<(&Deployed, &Transform)>,
    players: Res<OtherPlayers>,
    mut targets: ResMut<Targets>,
    mut selection: ResMut<Selection>,
    mut orders: MessageWriter<ToServer>,
    mut last_click: Local<Option<(EntityId, f32)>>,
) {
    let layout = HexLayout::pointy();
    let (camera, camera_transform) = camera.into_inner();
    let now = time.elapsed_secs();

    for MapClick(hex) in clicks.read() {
        let on_cell = |unit: &Deployed| layout.world_pos_to_hex(unit.position) == *hex;

        let is_mine = |unit: &Deployed| unit.is_unit && unit.side == Side::Mine;
        let find = |wanted: &dyn Fn(&Deployed) -> bool| {
            units.iter().map(|(unit, _)| unit).find(|unit| on_cell(unit) && wanted(unit))
        };
        let mine = find(&is_mine);
        let enemy = find(&|unit| unit.side == Side::Opponent && !players.is_ally(unit));
        let ally = find(&|unit| players.is_ally(unit));

        match (selection.clone(), mine) {
            // this click plays the card
            (Selection::Card(_), _) => {
                *last_click = None;
            }
            // a click on one of the player's units
            (_, Some(unit)) => {
                let id = unit.id;
                let double = last_click
                    .is_some_and(|(last_id, at)| last_id == id && now - at < DOUBLE_CLICK_SECS);
                if double {
                    // select every own unit on the screen
                    let all: Vec<EntityId> = units
                        .iter()
                        .filter(|(unit, transform)| {
                            is_mine(unit)
                                && is_on_screen(camera, camera_transform, transform.translation)
                        })
                        .map(|(unit, _)| unit.id)
                        .collect();
                    *selection = Selection::Units(all);
                    *last_click = None;
                } else {
                    *last_click = Some((id, now));
                    let only_this_one = Selection::Units(vec![id]);
                    *selection = if *selection == only_this_one {
                        Selection::Nothing
                    } else {
                        only_this_one
                    };
                }
            }
            // no own unit on the cell: order the units that are already selected
            (Selection::Units(ids), None) => {
                *last_click = None;
                let target = match (enemy, ally) {
                    (Some(enemy), _) => Target::Entity { id: enemy.id },
                    // an ally is not a target
                    (None, Some(_)) => continue,
                    (None, None) => {
                        let center = layout.hex_to_world_pos(*hex);
                        Target::Cell { x: center.x, y: center.y }
                    }
                };
                for id in &ids {
                    targets.set(*id, enemy.map(|enemy| enemy.id));
                }
                // the units stay selected: the player can send them again
                let updates = ids.into_iter().map(|id| UpdateCardTarget { id, target }).collect();
                orders.write(ToServer(ClientMsg::Game(GameMsg::UpdateCardsTargets { updates })));
            }
            (Selection::Nothing, None) => {}
        }
    }
}

/// keep the drawn rings in sync with the current selection
pub fn show_selected_units(
    mut commands: Commands,
    mut selection: ResMut<Selection>,
    units: Res<Units>,
    rings: Query<(Entity, &ChildOf), With<SelectionRing>>,
    model: Res<SelectionRingModel>,
) {
    // drop the ids that are not in units.entities any more (dead or out of sight);
    // touch the selection only when something actually changed
    if let Selection::Units(ids) = &*selection {
        let kept: Vec<EntityId> = ids
            .iter()
            .copied()
            .filter(|id| units.entities.contains_key(id))
            .collect();
        if kept.len() != ids.len() {
            *selection = if kept.is_empty() {
                Selection::Nothing
            } else {
                Selection::Units(kept)
            };
        }
    }

    let selected: Vec<Entity> = match &*selection {
        Selection::Units(ids) => ids.iter().filter_map(|id| units.entities.get(id).copied()).collect(),
        _ => Vec::new(),
    };

    // despawn the rings whose parent is not selected
    for (ring, parent) in rings.iter() {
        if !selected.contains(&parent.0) {
            commands.entity(ring).despawn();
        }
    }

    // give a ring to each selected unit that has none
    for unit in selected {
        let has_ring = rings.iter().any(|(_, parent)| parent.0 == unit);
        if !has_ring {
            commands.entity(unit).with_child((
                SelectionRing,
                Mesh3d(model.mesh.clone()),
                MeshMaterial3d(model.material.clone()),
                Transform::from_xyz(0.0, RING_HEIGHT, 0.0),
            ));
        }
    }
}
