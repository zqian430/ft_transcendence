//! The fog of war: the explored cells the player does not see right now are darker.

use std::collections::HashSet;
use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;
use game_protocol::{GameEvent, ServerMsg};
use hexx::{Hex, HexLayout};

use crate::game_state::AppState;
use crate::network::FromServer;
use crate::parse_map::CurrentMap;

// the full cell, so fogged neighbours join
const FOG_RADIUS: f32 = 1.0;
// tall enough to cover trees and mountains
const FOG_HEIGHT: f32 = 1.2;
// dark and see-through: the terrain stays readable under the fog
const FOG_COLOR: Color = Color::srgba(0.02, 0.02, 0.05, 0.55);

#[derive(Resource, Default)]
pub struct Vision {
    visible: HashSet<Hex>,
}

impl Vision {
    pub fn is_visible(&self, hex: Hex) -> bool {
        self.visible.contains(&hex)
    }
}

pub fn receive_vision(mut messages: MessageReader<FromServer>, mut vision: ResMut<Vision>) {
    for FromServer(message) in messages.read() {
        match message {
            ServerMsg::Game(GameEvent::Snapshot { visible, .. }) => {
                vision.visible = visible.iter().copied().collect();
            }
            ServerMsg::Game(GameEvent::VisionChanged { visible, hidden }) => {
                for hex in visible {
                    vision.visible.insert(*hex);
                }
                for hex in hidden {
                    vision.visible.remove(hex);
                }
            }
            _ => {}
        }
    }
}

#[derive(Component)]
pub struct FogCell(Hex);

#[derive(Resource)]
pub struct FogModel {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

impl FromWorld for FogModel {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let mesh = meshes.add(Extrusion::new(RegularPolygon::new(FOG_RADIUS, 6), FOG_HEIGHT));

        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let material = materials.add(StandardMaterial {
            base_color: FOG_COLOR,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });

        FogModel { mesh, material }
    }
}

pub fn spawn_fog(
    mut commands: Commands,
    map: Res<CurrentMap>,
    model: Res<FogModel>,
    fog: Query<&FogCell>,
) {
    if !map.is_changed() {
        return;
    }
    let existing: HashSet<Hex> = fog.iter().map(|fog_cell| fog_cell.0).collect();
    let layout = HexLayout::pointy();
    for hex in map.cells.keys() {
        if existing.contains(hex) {
            continue;
        }
        let p = layout.hex_to_world_pos(*hex);
        commands.spawn((
            FogCell(*hex),
            Mesh3d(model.mesh.clone()),
            MeshMaterial3d(model.material.clone()),
            Transform::from_translation(Vec3::new(p.x, FOG_HEIGHT / 2.0, p.y))
                .with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
            Visibility::Hidden,
        ));
    }
}

pub fn show_fog(
    vision: Res<Vision>,
    mut fog: Query<(&FogCell, &mut Visibility)>,
    added: Query<(), Added<FogCell>>,
) {
    if !vision.is_changed() && added.is_empty() {
        return;
    }
    for (fog_cell, mut visibility) in fog.iter_mut() {
        let wanted = if vision.is_visible(fog_cell.0) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if *visibility != wanted {
            *visibility = wanted;
        }
    }
}

pub fn clear_fog(mut commands: Commands, mut vision: ResMut<Vision>, fog: Query<Entity, With<FogCell>>) {
    vision.visible.clear();
    for entity in fog.iter() {
        commands.entity(entity).despawn();
    }
}

pub struct FogPlugin;

impl Plugin for FogPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Vision>()
            .init_resource::<FogModel>()
            .add_systems(
                Update,
                (
                    receive_vision,
                    (spawn_fog, show_fog)
                        .chain()
                        .run_if(in_state(AppState::InGame)),
                )
                    .chain(),
            )
            .add_systems(OnExit(AppState::InGame), clear_fog);
    }
}
