//! The cell under the mouse, highlighted on the map.

use bevy::prelude::*;
use hexx::HexLayout;

use crate::game_state::AppState;
use crate::mouse::HoveredCell;

// flat hexagon drawn on the cell under the mouse, slightly smaller than a cell
const HOVER_RADIUS: f32 = 0.92;
// above the ground tiles so it does not fight with the ground material
const HOVER_HEIGHT: f32 = 0.12;
// white, semi-transparent, see-through highlight
const HOVER_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.35);

/// the one entity drawn on the hovered cell
#[derive(Component)]
pub struct HoverHighlight;

/// mesh and material for the hover highlight, created once and shared
#[derive(Resource)]
pub struct HoverModel {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

impl FromWorld for HoverModel {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let mesh = meshes.add(RegularPolygon::new(HOVER_RADIUS, 6));

        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let material = materials.add(StandardMaterial {
            base_color: HOVER_COLOR,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });

        HoverModel { mesh, material }
    }
}

/// draw the hover highlight on the cell under the mouse
pub fn show_hovered_cell(
    mut commands: Commands,
    hovered: Res<HoveredCell>,
    model: Res<HoverModel>,
    mut highlight: Query<(&mut Transform, &mut Visibility), With<HoverHighlight>>,
) {
    let changed = hovered.is_changed();
    let mut found = false;
    let mut just_hidden = false;

    for (mut transform, mut visibility) in highlight.iter_mut() {
        found = true;
        if *visibility == Visibility::Hidden && hovered.0.is_some() {
            just_hidden = true;
        }
        if changed || just_hidden {
            match hovered.0 {
                Some(hex) => {
                    let p = HexLayout::pointy().hex_to_world_pos(hex);
                    *transform = Transform::from_translation(Vec3::new(p.x, HOVER_HEIGHT, p.y))
                        .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
                    *visibility = Visibility::Inherited;
                }
                None => *visibility = Visibility::Hidden,
            }
        }
    }

    if !found {
        commands.spawn((
            HoverHighlight,
            Mesh3d(model.mesh.clone()),
            MeshMaterial3d(model.material.clone()),
            Visibility::Hidden,
        ));
    }
}

/// despawn the hover highlight so a new match spawns a new one
pub fn remove_hover_highlight(
    mut commands: Commands,
    highlight: Query<Entity, With<HoverHighlight>>,
) {
    for entity in highlight.iter() {
        commands.entity(entity).despawn();
    }
}

pub struct HoverPlugin;

impl Plugin for HoverPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HoverModel>()
            .add_systems(
                Update,
                show_hovered_cell
                    .after(crate::mouse::update_hovered_cell)
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(OnExit(AppState::InGame), remove_hover_highlight);
    }
}
