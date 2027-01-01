//! a ring that grows and fades where a card was just played

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use game_protocol::{Element, GameEvent, ServerMsg};
use hexx::HexLayout;

use crate::game_state::{AppState, FrameSet};
use crate::map::fog::Vision;
use crate::map::marks::unlit;
use crate::network::FromServer;
use crate::players::{OtherPlayers, receive_players};
use crate::ui::element_screen::color_of;
use crate::units::models::Side;

/// how many seconds the ring keeps growing
const LANDING_SECONDS: f32 = 0.7;
/// the ring starts at this scale
const START_SCALE: f32 = 0.2;
/// the ring ends at this scale
const END_SCALE: f32 = 1.6;
/// inner radius of the ring
const RING_INNER: f32 = 0.75;
/// outer radius of the ring
const RING_OUTER: f32 = 0.9;
/// height at which the ring floats above the ground
const RING_HEIGHT: f32 = 0.2;

/// the element of the player: game-server never sends the player their own name,
/// so it is tracked separately from OtherPlayers
#[derive(Resource, Default)]
struct OwnElement(Option<Element>);

/// the ring shape, shared by every landing effect
#[derive(Resource)]
struct RingShape(Handle<Mesh>);

impl FromWorld for RingShape {
    fn from_world(world: &mut World) -> Self {
        RingShape(world.resource_mut::<Assets<Mesh>>().add(Torus::new(RING_INNER, RING_OUTER)))
    }
}

/// one ring that is still growing and fading
#[derive(Component)]
struct Landing {
    timer: Timer,
    material: Handle<StandardMaterial>,
}

/// remembers the player's own element from the server
fn receive_own_element(
    mut messages: MessageReader<FromServer>,
    players: Res<OtherPlayers>,
    mut own: ResMut<OwnElement>,
) {
    for FromServer(message) in messages.read() {
        match message {
            ServerMsg::Game(GameEvent::Snapshot { element, .. }) => {
                own.0 = *element;
            }
            ServerMsg::Game(GameEvent::ElementChosen { player, element })
                if players.side_of(Some(player)) == Side::Mine =>
            {
                own.0 = Some(*element);
            }
            _ => {}
        }
    }
}

/// the element of a player, None if they have not chosen one yet
fn element_of(name: &str, players: &OtherPlayers, own: &OwnElement) -> Option<Element> {
    let other = players.teammates.iter().chain(&players.opponents).find(|player| player.name == name);
    match other {
        Some(player) => player.element,
        None => own.0,
    }
}

/// starts a ring for each card played by the player or in their sight
fn receive_landings(
    mut commands: Commands,
    mut messages: MessageReader<FromServer>,
    shape: Res<RingShape>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    players: Res<OtherPlayers>,
    own: Res<OwnElement>,
    vision: Res<Vision>,
) {
    for FromServer(message) in messages.read() {
        let ServerMsg::Game(GameEvent::CardPlayed { player, x, y, .. }) = message else {
            continue;
        };
        let layout = HexLayout::pointy();
        let cell = layout.world_pos_to_hex(Vec2::new(*x, *y));
        // game-server tells everybody: the fog must hide the other cards
        if players.side_of(Some(player)) != Side::Mine && !vision.is_visible(cell) {
            continue;
        }
        let color = element_of(player, &players, &own).map_or(Color::WHITE, color_of);
        let material = materials.add(StandardMaterial { alpha_mode: AlphaMode::Blend, ..unlit(color) });
        let p = layout.hex_to_world_pos(cell);
        commands.spawn((
            DespawnOnExit(AppState::InGame),
            Landing {
                timer: Timer::from_seconds(LANDING_SECONDS, TimerMode::Once),
                material: material.clone(),
            },
            NotShadowCaster,
            Mesh3d(shape.0.clone()),
            MeshMaterial3d(material),
            Transform::from_xyz(p.x, RING_HEIGHT, p.y).with_scale(Vec3::splat(START_SCALE)),
        ));
    }
}

/// grows every ring and fades its colour until it disappears
fn grow_landings(
    mut commands: Commands,
    time: Res<Time>,
    mut landings: Query<(Entity, &mut Landing, &mut Transform)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (entity, mut landing, mut transform) in &mut landings {
        landing.timer.tick(time.delta());
        if landing.timer.is_finished() {
            commands.entity(entity).despawn();
            continue;
        }
        transform.scale = Vec3::splat(START_SCALE.lerp(END_SCALE, landing.timer.fraction()));
        if let Some(mut material) = materials.get_mut(&landing.material) {
            material.base_color.set_alpha(landing.timer.fraction_remaining());
        }
    }
}

pub struct LandingPlugin;

impl Plugin for LandingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OwnElement>()
            .init_resource::<RingShape>()
            .add_systems(
                Update,
                (
                    receive_own_element.in_set(FrameSet::Receive).after(receive_players),
                    (receive_landings, grow_landings).chain().in_set(FrameSet::Show),
                ),
            );
    }
}
