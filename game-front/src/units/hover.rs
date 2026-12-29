//! The cell under the mouse, highlighted on the map.

use bevy::prelude::*;
use hexx::HexLayout;

use crate::game_state::AppState;
use crate::map::marks::{Mark, lying_on};
use crate::mouse::HoveredCell;

// flat hexagon drawn on the cell under the mouse, slightly smaller than a cell
const HOVER_RADIUS: f32 = 0.92;
// above the ground tiles so it does not fight with the ground material
const HOVER_HEIGHT: f32 = 0.12;
// white, semi-transparent, see-through highlight
const HOVER_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.35);

/// the one entity drawn on the hovered cell
#[derive(Component)]
struct HoverHighlight;

#[derive(Resource)]
struct HoverModel(Mark);

impl FromWorld for HoverModel {
    fn from_world(world: &mut World) -> Self {
        HoverModel(Mark::new(world, RegularPolygon::new(HOVER_RADIUS, 6), HOVER_COLOR))
    }
}

/// hidden until the mouse is on a cell
fn spawn_highlight(mut commands: Commands, model: Res<HoverModel>) {
    commands.spawn((
        DespawnOnExit(AppState::InGame),
        HoverHighlight,
        model.0.at(Transform::default()),
        Visibility::Hidden,
    ));
}

/// draw the hover highlight on the cell under the mouse
fn show_hovered_cell(
    hovered: Res<HoveredCell>,
    highlight: Single<(&mut Transform, &mut Visibility), With<HoverHighlight>>,
) {
    if !hovered.is_changed() {
        return;
    }
    let (mut transform, mut visibility) = highlight.into_inner();
    match hovered.0 {
        Some(hex) => {
            *transform = lying_on(HexLayout::pointy().hex_to_world_pos(hex), HOVER_HEIGHT);
            *visibility = Visibility::Inherited;
        }
        None => *visibility = Visibility::Hidden,
    }
}

pub struct HoverPlugin;

impl Plugin for HoverPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HoverModel>()
            .add_systems(OnEnter(AppState::InGame), spawn_highlight)
            .add_systems(
                Update,
                show_hovered_cell
                    .after(crate::mouse::update_hovered_cell)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}
