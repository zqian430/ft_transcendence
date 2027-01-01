//! Who attacks whom: a small shot flies from the attacker to its target.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use game_protocol::{GameEvent, ServerMsg};

use crate::game_state::{AppState, FrameSet};
use crate::map::marks::unlit;
use crate::network::FromServer;
use crate::units::deployed::{Deployed, Units, receive_units};
use crate::units::models::SideMaterials;

/// how many seconds a shot takes to reach its target
const SHOT_SECONDS: f32 = 0.25;
/// size of a shot
const SHOT_RADIUS: f32 = 0.12;
/// height at which a shot flies above the ground
const SHOT_HEIGHT: f32 = 0.5;

/// mesh and materials of the shots, created once
#[derive(Resource)]
struct ShotModel {
    mesh: Handle<Mesh>,
    materials: SideMaterials,
}

impl FromWorld for ShotModel {
    fn from_world(world: &mut World) -> Self {
        let materials = SideMaterials::new(world, unlit);
        let mesh = world.resource_mut::<Assets<Mesh>>().add(Sphere::new(SHOT_RADIUS));
        ShotModel { mesh, materials }
    }
}

/// one shot on its way
#[derive(Component)]
struct Shot {
    timer: Timer,
    from: Vec3,
    to: Vec3,
}

/// starts a shot for each attack, in the colour of the attacker
fn receive_attacks(
    mut commands: Commands,
    mut messages: MessageReader<FromServer>,
    units: Res<Units>,
    deployed: Query<(&Deployed, &Transform)>,
    model: Res<ShotModel>,
) {
    let drawn = |id| units.entities.get(id).and_then(|&e| deployed.get(e).ok());
    for FromServer(message) in messages.read() {
        let ServerMsg::Game(GameEvent::Attacks { attacks }) = message else {
            continue;
        };
        for attack in attacks {
            let (Some((attacker, start)), Some((_, end))) =
                (drawn(&attack.attacker), drawn(&attack.target))
            else {
                continue;
            };
            let from = start.translation + Vec3::Y * SHOT_HEIGHT;
            let to = end.translation + Vec3::Y * SHOT_HEIGHT;
            commands.spawn((
                DespawnOnExit(AppState::InGame),
                Shot { timer: Timer::from_seconds(SHOT_SECONDS, TimerMode::Once), from, to },
                NotShadowCaster,
                Mesh3d(model.mesh.clone()),
                MeshMaterial3d(model.materials.get(attacker.side)),
                Transform::from_translation(from),
            ));
        }
    }
}

/// moves every shot towards its target and removes it once there
fn move_shots(
    mut commands: Commands,
    time: Res<Time>,
    mut shots: Query<(Entity, &mut Shot, &mut Transform)>,
) {
    for (entity, mut shot, mut transform) in &mut shots {
        if shot.timer.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
        } else {
            transform.translation = shot.from.lerp(shot.to, shot.timer.fraction());
        }
    }
}

pub struct AttacksPlugin;

impl Plugin for AttacksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShotModel>().add_systems(
            Update,
            (
                // before receive_units: a target killed by this hit is still drawn
                receive_attacks.in_set(FrameSet::Receive).before(receive_units),
                move_shots.in_set(FrameSet::Show),
            ),
        );
    }
}
