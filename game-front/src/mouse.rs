use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;
use hexx::{Hex, HexLayout};

use crate::camera::ortho_cam::OrthoCam;
use crate::game_state::FrameSet;
use crate::map::current::CurrentMap;
use crate::ui::chat::ChatPanel;
use crate::ui::minimap::MinimapPanel;
use crate::ui::shop::ShopPanel;

// the map cell under the mouse, None when the mouse is not on the map
#[derive(Resource, Default)]
pub struct HoveredCell(pub Option<Hex>);

// the player clicked on a cell of the map (never sent when they drag the camera)
#[derive(Message)]
pub struct MapClick(pub Hex);

pub fn update_hovered_cell(
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform), With<OrthoCam>>,
    map: Res<CurrentMap>,
    in_front: Query<&Hovered, Or<(With<Button>, With<ChatPanel>, With<MinimapPanel>, With<ShopPanel>)>>,
    mut hovered: ResMut<HoveredCell>,
) {
    let (camera, camera_transform) = *camera;
    // a card, a button or a panel is in front of the map: a click on it is not a click on the cell behind
    let on_ui = in_front.iter().any(|hovered| hovered.get());
    let cell = cell_under_mouse(&window, camera, camera_transform)
        .filter(|cell| !on_ui && map.cells.contains_key(cell));

    // only when it changes, not on every frame
    if cell != hovered.0 {
        debug!("cell under the mouse: {cell:?}");
        hovered.0 = cell;
    }
}

fn cell_under_mouse(window: &Window, camera: &Camera, transform: &GlobalTransform) -> Option<Hex> {
    let mouse = window.cursor_position()?;
    // the line that goes from the camera through the mouse, into the scene
    let ray = camera.viewport_to_world(transform, mouse).ok()?;
    // where this line touches the ground (y = 0)
    let distance = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))?;
    let point = ray.get_point(distance);
    // same layout as draw_map, the other way round: from a position to a cell
    Some(HexLayout::pointy().world_pos_to_hex(Vec2::new(point.x, point.z)))
}

pub struct MousePlugin;

impl Plugin for MousePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HoveredCell>()
            .add_message::<MapClick>()
            .add_systems(Update, update_hovered_cell.in_set(FrameSet::Play));
    }
}
