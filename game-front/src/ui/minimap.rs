//! The minimap: what the player has explored, with the fog, the resource points, the units and
//! the buildings they see. It is turned like the camera; a click on it moves the camera

use std::time::Duration;

use bevy::asset::RenderAssetUsages;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::time::common_conditions::on_timer;
use bevy::ui::RelativeCursorPosition;
use game_protocol::CellTerrain;
use hexx::{Hex, HexLayout, HexOrientation, OffsetHexMode};

use crate::camera::controls::drag_or_click;
use crate::camera::ortho_cam::{OrthoCam, ortho_setup};
use crate::game_state::{AppState, FrameSet};
use crate::map::current::CurrentMap;
use crate::map::fog::Vision;
use crate::map::resource_owners::ResourceOwners;
use crate::players::OtherPlayers;
use crate::ui::shared::{PANEL_COLOR, PANEL_RADIUS};
use crate::units::deployed::Deployed;

/// size of the picture, in pixels: the shape of a square map seen by the camera
const WIDTH: usize = 240;
const HEIGHT: usize = 144;
const SIZE: Vec2 = Vec2::new(WIDTH as f32, HEIGHT as f32);
/// the picture is not drawn again on every frame
const REFRESH: Duration = Duration::from_millis(200);
/// around the map, in the unit of the map (the radius of a cell)
const MARGIN: f32 = 1.5;
/// fits on the right of the hand and under the chat, on a small screen too
const MIN_WIDTH: Val = Val::Px(186.0);
const MAX_WIDTH: Val = Val::Px(300.0);

const UNKNOWN_COLOR: Color = Color::srgb(0.13, 0.13, 0.15);
const FREE_RESOURCE_COLOR: Color = Color::WHITE;
/// how much light is left in the fog
const FOG_LIGHT: f32 = 0.45;

const UNIT_RADIUS: f32 = 2.5;
const BUILDING_RADIUS: f32 = 3.0;
const BASE_RADIUS: f32 = 5.0;
const RESOURCE_RADIUS: f32 = 4.5;

/// cell at (column, row) of the rectangular map, the same as in game-server (hex_at_grid)
fn hex_at_grid(column: i32, row: i32) -> Hex {
    Hex::from_offset_coordinates([column, row], OffsetHexMode::Odd, HexOrientation::Pointy)
}

fn is_in_map(hex: Hex, size: UVec2) -> bool {
    let [column, row] = hex.to_offset_coordinates(OffsetHexMode::Odd, HexOrientation::Pointy);
    let size = size.as_ivec2();
    (0..size.x).contains(&column) && (0..size.y).contains(&row)
}

/// from the ground of the map to the picture, and back
#[derive(Clone, Copy)]
struct Projection2d {
    /// where "right" and "up" of the screen go on the ground
    right: Vec2,
    up: Vec2,
    /// what is in the top left corner of the picture
    corner: Vec2,
    /// pixels for one unit of the map
    scale: f32,
}

impl Projection2d {
    /// the whole map fits in the picture
    fn new(camera: &Transform, size: UVec2) -> Self {
        let on_ground = |direction: Dir3| Vec2::new(direction.x, direction.z);
        let mut projection = Self {
            right: on_ground(camera.right()),
            up: on_ground(camera.up()),
            corner: Vec2::ZERO,
            scale: 1.0,
        };
        let last = size.as_ivec2() - 1;
        let corners = [(0, 0), (last.x, 0), (0, last.y), (last.x, last.y)]
            .map(|(x, y)| projection.to_picture(HexLayout::pointy().hex_to_world_pos(hex_at_grid(x, y))));
        let bounds = Rect::from_corners(corners[0], corners[1])
            .union_point(corners[2])
            .union_point(corners[3])
            .inflate(MARGIN);
        projection.scale = (SIZE / bounds.size()).min_element();
        projection.corner = bounds.center() - SIZE / projection.scale / 2.0;
        projection
    }

    fn to_picture(self, ground: Vec2) -> Vec2 {
        (Vec2::new(ground.dot(self.right), -ground.dot(self.up)) - self.corner) * self.scale
    }

    fn to_ground(self, pixel: Vec2) -> Vec2 {
        let seen = pixel / self.scale + self.corner;
        self.right * seen.x - self.up * seen.y / self.up.length_squared()
    }

    /// the pixel in the middle of the screen
    fn camera_center(self, camera: &Transform) -> Vec2 {
        let position = camera.translation;
        let seen = Vec2::new(position.dot(*camera.right()), -position.dot(*camera.up()));
        (seen - self.corner) * self.scale
    }
}

/// on the picture
#[derive(Component)]
pub struct Minimap {
    projection: Projection2d,
    /// the cell under each pixel, None outside the map
    cells: Vec<Option<Hex>>,
    /// the mouse was pressed on the minimap and is not released yet
    held: bool,
}

/// the picture and what is around it
#[derive(Component)]
pub struct MinimapPanel;

/// the part of the map that is on the screen
#[derive(Component)]
struct ViewFrame;

/// run condition: the mouse is used on the minimap, it must not move the map behind
pub fn is_using_minimap(
    panel: Query<&Hovered, With<MinimapPanel>>,
    minimap: Query<&Minimap>,
) -> bool {
    panel.iter().any(|hovered| hovered.get()) || minimap.iter().any(|minimap| minimap.held)
}

fn minimap_ui(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    map: Res<CurrentMap>,
    camera: Single<&Transform, With<OrthoCam>>,
) {
    let projection = Projection2d::new(&camera, map.size);
    let cells = (0..WIDTH * HEIGHT)
        .map(|index| {
            let pixel = Vec2::new((index % WIDTH) as f32, (index / WIDTH) as f32) + 0.5;
            let cell = HexLayout::pointy().world_pos_to_hex(projection.to_ground(pixel));
            is_in_map(cell, map.size).then_some(cell)
        })
        .collect();
    let image = images.add(Image::new(
        Extent3d { width: WIDTH as u32, height: HEIGHT as u32, ..default() },
        TextureDimension::D2,
        vec![0; WIDTH * HEIGHT * 4],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ));

    commands
        .spawn((
            DespawnOnExit(AppState::InGame),
            MinimapPanel,
            Hovered::default(),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(12.0),
                bottom: Val::Px(20.0),
                width: Val::Vw(20.0),
                min_width: MIN_WIDTH,
                max_width: MAX_WIDTH,
                padding: UiRect::all(Val::Px(4.0)),
                border_radius: BorderRadius::all(PANEL_RADIUS),
                ..default()
            },
            BackgroundColor(PANEL_COLOR),
        ))
        .with_children(|panel| {
            panel
                .spawn((
                    Minimap { projection, cells, held: false },
                    ImageNode::new(image),
                    RelativeCursorPosition::default(),
                    Node {
                        width: Val::Percent(100.0),
                        aspect_ratio: Some(SIZE.x / SIZE.y),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                ))
                .with_child((
                    ViewFrame,
                    Pickable::IGNORE,
                    Node {
                        position_type: PositionType::Absolute,
                        border: UiRect::all(Val::Px(1.5)),
                        ..default()
                    },
                    BorderColor::all(Color::WHITE),
                ));
        });
}

fn terrain_color(terrain: CellTerrain) -> Color {
    match terrain {
        CellTerrain::Water => Color::srgb(0.3, 0.6, 0.75),
        CellTerrain::Mud => Color::srgb(0.5, 0.36, 0.25),
        CellTerrain::Desert => Color::srgb(0.85, 0.75, 0.5),
        CellTerrain::Plain => Color::srgb(0.6, 0.75, 0.35),
        CellTerrain::Forest => Color::srgb(0.25, 0.5, 0.25),
        CellTerrain::Mountain => Color::srgb(0.55, 0.55, 0.55),
    }
}

fn darker(color: Color, light: f32) -> Color {
    let color = color.to_srgba();
    Color::srgb(color.red * light, color.green * light, color.blue * light)
}

enum Shape {
    Circle,
    Square,
    Diamond,
}

/// a coloured shape with a black edge, to be seen on every terrain
fn draw_shape(pixels: &mut [u8], center: Vec2, shape: Shape, radius: f32, color: Color) {
    let edge = radius + 1.0;
    let first = (center - edge).max(Vec2::ZERO).as_uvec2();
    let last = (center + edge).max(Vec2::ZERO).as_uvec2().min(SIZE.as_uvec2() - 1);
    for y in first.y..=last.y {
        for x in first.x..=last.x {
            let from_center = (Vec2::new(x as f32, y as f32) + 0.5 - center).abs();
            let distance = match shape {
                Shape::Circle => from_center.length(),
                Shape::Square => from_center.max_element(),
                Shape::Diamond => from_center.element_sum(),
            };
            let index = (y as usize * WIDTH + x as usize) * 4;
            if distance <= radius {
                pixels[index..index + 4].copy_from_slice(&color.to_srgba().to_u8_array());
            } else if distance <= edge {
                pixels[index..index + 4].copy_from_slice(&[0, 0, 0, 255]);
            }
        }
    }
}

fn draw_minimap(
    mut images: ResMut<Assets<Image>>,
    minimap: Single<(&Minimap, &ImageNode)>,
    map: Res<CurrentMap>,
    vision: Res<Vision>,
    owners: Res<ResourceOwners>,
    players: Res<OtherPlayers>,
    deployed: Query<&Deployed>,
) {
    let (minimap, picture) = *minimap;
    let Some(mut image) = images.get_mut(&picture.image) else {
        return;
    };
    let Some(pixels) = image.data.as_mut() else {
        return;
    };

    for (pixel, cell) in pixels.as_chunks_mut::<4>().0.iter_mut().zip(&minimap.cells) {
        let color = match cell.map(|hex| (hex, map.cells.get(&hex))) {
            // outside the map
            None => Color::NONE,
            Some((_, None)) => UNKNOWN_COLOR,
            Some((hex, Some(cell))) if vision.is_visible(hex) => terrain_color(cell.terrain),
            Some((_, Some(cell))) => darker(terrain_color(cell.terrain), FOG_LIGHT),
        };
        *pixel = color.to_srgba().to_u8_array();
    }

    for hex in &map.resources {
        let center = minimap.projection.to_picture(HexLayout::pointy().hex_to_world_pos(*hex));
        let color = match owners.0.get(hex) {
            Some(owner) => players.side_of(Some(owner)).color(),
            None => FREE_RESOURCE_COLOR,
        };
        draw_shape(pixels, center, Shape::Diamond, RESOURCE_RADIUS, color);
    }

    // the units last: they stay visible in front of a building
    for units in [false, true] {
        for entity in deployed.iter().filter(|entity| entity.is_unit == units) {
            let center = minimap.projection.to_picture(entity.position);
            let is_base = map.bases.contains(&HexLayout::pointy().world_pos_to_hex(entity.position));
            let (shape, radius) = match units {
                true => (Shape::Circle, UNIT_RADIUS),
                false if is_base => (Shape::Square, BASE_RADIUS),
                false => (Shape::Square, BUILDING_RADIUS),
            };
            draw_shape(pixels, center, shape, radius, entity.side.color());
        }
    }
}

fn move_camera(
    input: Res<ButtonInput<MouseButton>>,
    minimap: Single<(&mut Minimap, &RelativeCursorPosition)>,
    mut camera: Single<&mut Transform, With<OrthoCam>>,
) {
    let (mut minimap, cursor) = minimap.into_inner();
    if input.just_pressed(MouseButton::Left) && cursor.cursor_over() {
        minimap.held = true;
    } else if !input.pressed(MouseButton::Left) {
        minimap.held = false;
    }
    let Some(cursor) = cursor.normalized.filter(|_| minimap.held) else {
        return;
    };
    // the mouse can go out of the minimap while the button is pressed: the camera stays on the map
    let pixel = (cursor + 0.5).clamp(Vec2::ZERO, Vec2::ONE) * SIZE;
    let projection = minimap.projection;
    let from = projection.to_ground(projection.camera_center(&camera));
    let distance = projection.to_ground(pixel) - from;
    camera.translation += Vec3::new(distance.x, 0.0, distance.y);
}

fn show_view_frame(
    minimap: Single<&Minimap>,
    camera: Single<(&Transform, &Projection), With<OrthoCam>>,
    mut frame: Single<&mut Node, With<ViewFrame>>,
) {
    let (transform, projection) = *camera;
    let Projection::Orthographic(ortho) = projection else {
        return;
    };
    let size = ortho.area.size() * minimap.projection.scale;
    let corner = 100.0 * (minimap.projection.camera_center(transform) - size / 2.0) / SIZE;
    let size = 100.0 * size / SIZE;
    let wanted = Node {
        left: Val::Percent(corner.x),
        top: Val::Percent(corner.y),
        width: Val::Percent(size.x),
        height: Val::Percent(size.y),
        ..frame.clone()
    };
    frame.set_if_neq(wanted);
}

pub struct MinimapPlugin;

impl Plugin for MinimapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), minimap_ui.after(ortho_setup)).add_systems(
            Update,
            (
                // after: the release of the mouse must not be a click on the map behind
                move_camera.after(drag_or_click).in_set(FrameSet::Play),
                show_view_frame.in_set(FrameSet::Show),
                draw_minimap.run_if(on_timer(REFRESH)).in_set(FrameSet::Show),
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera() -> Transform {
        Transform::from_xyz(50.0, 50.0, 50.0).looking_at(Vec3::ZERO, Vec3::Y)
    }

    #[test]
    fn the_whole_map_is_in_the_picture() {
        let projection = Projection2d::new(&camera(), UVec2::new(32, 20));
        for (x, y) in [(0, 0), (31, 0), (0, 19), (31, 19)] {
            let pixel = projection.to_picture(HexLayout::pointy().hex_to_world_pos(hex_at_grid(x, y)));
            assert!(pixel.cmpgt(Vec2::ZERO).all() && pixel.cmplt(SIZE).all(), "{pixel}");
        }
    }

    #[test]
    fn the_map_is_a_rectangle() {
        let size = UVec2::new(32, 20);
        assert!(is_in_map(hex_at_grid(0, 19), size) && is_in_map(hex_at_grid(31, 19), size));
        assert!(!is_in_map(hex_at_grid(-1, 19), size) && !is_in_map(hex_at_grid(31, 20), size));
    }

    #[test]
    fn a_click_finds_the_place_it_shows() {
        let projection = Projection2d::new(&camera(), UVec2::new(32, 32));
        let place = Vec2::new(12.0, 34.0);
        assert!(projection.to_ground(projection.to_picture(place)).distance(place) < 0.01);
        // the camera looks at the middle of the ground
        let center = projection.to_ground(projection.camera_center(&camera()));
        assert!(center.length() < 0.01);
    }
}
