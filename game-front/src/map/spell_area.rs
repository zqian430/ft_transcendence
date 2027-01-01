//! the area of a spell that was just cast

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use game_protocol::{GameEvent, ServerMsg};
use hexx::{Hex, HexLayout};

use crate::cards::{CardKind, kind_of};
use crate::game_state::{AppState, FrameSet};
use crate::map::fog::Vision;
use crate::map::marks::{lying_on, unlit};
use crate::network::FromServer;
use crate::players::OtherPlayers;
use crate::units::models::Side;

/// radius of one cell, in world units
const CELL_RADIUS: f32 = 0.92;
/// height at which the area is drawn, just above the ground so it does not fight the terrain
const CELL_HEIGHT: f32 = 0.18;
/// how long a spell area stays lit before it fades away
const AREA_SECONDS: f32 = 1.5;
/// alpha of the area colour while it is lit
const AREA_ALPHA: f32 = 0.6;

/// colour of each spell; anything else is white
pub fn color_of(card: &str) -> Color {
    match card {
        "Fireball" => Color::srgb(1.0, 0.35, 0.05),
        "Heal" => Color::srgb(0.2, 0.9, 0.3),
        "Freeze" => Color::srgb(0.45, 0.85, 1.0),
        "War drum" => Color::srgb(1.0, 0.8, 0.1),
        "Shield" => Color::srgb(0.3, 0.45, 1.0),
        _ => Color::WHITE,
    }
}

/// the mesh of one cell, created once and shared by every area
#[derive(Resource)]
struct CellShape(Handle<Mesh>);

impl FromWorld for CellShape {
    fn from_world(world: &mut World) -> Self {
        CellShape(world.resource_mut::<Assets<Mesh>>().add(RegularPolygon::new(CELL_RADIUS, 6)))
    }
}

/// one cast: its own timer and its own material, so each cast fades at its own time
#[derive(Component)]
struct SpellArea {
    timer: Timer,
    material: Handle<StandardMaterial>,
}

/// light up every cell of the area; fade_areas turns it down again
fn spawn_area(
    commands: &mut Commands,
    shape: &CellShape,
    materials: &mut Assets<StandardMaterial>,
    card: &str,
    center: Hex,
    radius: u32,
    seconds: f32,
) {
    let material = materials.add(unlit(color_of(card).with_alpha(AREA_ALPHA)));
    commands
        .spawn((
            DespawnOnExit(AppState::InGame),
            SpellArea {
                timer: Timer::from_seconds(seconds, TimerMode::Once),
                material: material.clone(),
            },
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|root| {
            for cell in center.range(radius) {
                let world = HexLayout::pointy().hex_to_world_pos(cell);
                root.spawn((
                    NotShadowCaster,
                    Mesh3d(shape.0.clone()),
                    MeshMaterial3d(material.clone()),
                    lying_on(world, CELL_HEIGHT),
                ));
            }
        });
}

/// lights up the area of each spell cast by the player or in their sight
fn receive_spells(
    mut commands: Commands,
    mut messages: MessageReader<FromServer>,
    shape: Res<CellShape>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    players: Res<OtherPlayers>,
    vision: Res<Vision>,
) {
    for FromServer(message) in messages.read() {
        let ServerMsg::Game(event) = message else {
            continue;
        };
        match event {
            GameEvent::CardPlayed { player, card, x, y } => {
                let CardKind::Spell { radius, .. } = kind_of(card) else {
                    continue;
                };
                let center = HexLayout::pointy().world_pos_to_hex(Vec2::new(*x, *y));
                // game-server tells everybody: the fog must hide the other spells
                let ours = players.side_of(Some(player)) == Side::Mine;
                let seen = center.range(radius).any(|cell| vision.is_visible(cell));
                if ours || seen {
                    spawn_area(&mut commands, &shape, &mut materials, card, center, radius, AREA_SECONDS);
                }
            }
            // a delayed spell: everybody is warned, even in the fog
            GameEvent::SpellIncoming { card, x, y, radius, in_secs, .. } => {
                let center = HexLayout::pointy().world_pos_to_hex(Vec2::new(*x, *y));
                let (radius, seconds) = (*radius as u32, *in_secs as f32);
                spawn_area(&mut commands, &shape, &mut materials, card, center, radius, seconds);
            }
            _ => {}
        }
    }
}

/// tick every area down and despawn it when its time is up
fn fade_areas(
    mut commands: Commands,
    time: Res<Time>,
    mut areas: Query<(Entity, &mut SpellArea)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (entity, mut area) in &mut areas {
        if area.timer.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
        } else if let Some(mut material) = materials.get_mut(&area.material) {
            material.base_color.set_alpha(AREA_ALPHA * area.timer.fraction_remaining());
        }
    }
}

pub struct SpellAreaPlugin;

impl Plugin for SpellAreaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CellShape>()
            .add_systems(Update, (receive_spells, fade_areas).chain().in_set(FrameSet::Show));
    }
}
