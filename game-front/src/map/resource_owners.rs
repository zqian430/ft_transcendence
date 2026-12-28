//! Who holds each resource point, shown around its well.

use std::collections::HashMap;

use bevy::prelude::*;
use game_protocol::{GameEvent, ServerMsg};
use hexx::{Hex, HexLayout};

use crate::game_state::AppState;
use crate::network::FromServer;
use crate::units::deployed::OtherPlayers;
use crate::units::models::Side;

// inner radius of the ring drawn around a resource point's well
const FLAG_INNER: f32 = 0.8;
// outer radius of the ring, outside the well
const FLAG_OUTER: f32 = 0.95;
// height of the ring's centre above the ground
const FLAG_HEIGHT: f32 = 0.1;

/// holder name per resource point cell (public so a minimap can read it later)
#[derive(Resource, Default)]
pub struct ResourceOwners(pub HashMap<Hex, String>);

/// one ring entity per held resource point
#[derive(Component)]
pub struct OwnerFlag {
    cell: Hex,
    side: Side,
}

/// mesh and material for the owner rings, created once and shared
#[derive(Resource)]
pub struct FlagModel {
    mesh: Handle<Mesh>,
    materials: [Handle<StandardMaterial>; 4],
}

impl FromWorld for FlagModel {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let mesh = meshes.add(Torus::new(FLAG_INNER, FLAG_OUTER));

        let mut assets = world.resource_mut::<Assets<StandardMaterial>>();
        let materials = [
            assets.add(StandardMaterial {
                base_color: Side::Mine.color(),
                unlit: true,
                ..default()
            }),
            assets.add(StandardMaterial {
                base_color: Side::Teammate.color(),
                unlit: true,
                ..default()
            }),
            assets.add(StandardMaterial {
                base_color: Side::Opponent.color(),
                unlit: true,
                ..default()
            }),
            assets.add(StandardMaterial {
                base_color: Side::Neutral.color(),
                unlit: true,
                ..default()
            }),
        ];

        FlagModel { mesh, materials }
    }
}

impl FlagModel {
    pub fn material(&self, side: Side) -> Handle<StandardMaterial> {
        match side {
            Side::Mine => self.materials[0].clone(),
            Side::Teammate => self.materials[1].clone(),
            Side::Opponent => self.materials[2].clone(),
            Side::Neutral => self.materials[3].clone(),
        }
    }
}

/// store the holder of each resource point from the server's snapshot and events
pub fn receive_resource_owners(
    mut messages: MessageReader<FromServer>,
    mut owners: ResMut<ResourceOwners>,
) {
    for FromServer(message) in messages.read() {
        match message {
            ServerMsg::Game(GameEvent::Snapshot { resource_owners, .. }) => {
                owners.0 = resource_owners.clone().into_iter().collect();
            }
            ServerMsg::Game(GameEvent::ResourcePointTaken { cell, owner }) => {
                owners.0.insert(*cell, owner.clone());
            }
            _ => {}
        }
    }
}

/// spawn or remove rings so they match who holds each resource point right now
pub fn show_resource_owners(
    mut commands: Commands,
    owners: Res<ResourceOwners>,
    players: Res<OtherPlayers>,
    model: Res<FlagModel>,
    flags: Query<(Entity, &OwnerFlag)>,
) {
    // redraw only when the holders or the player sides actually changed
    if !owners.is_changed() && !players.is_changed() {
        return;
    }

    let wanted: HashMap<Hex, Side> = owners
        .0
        .iter()
        .map(|(cell, name)| (*cell, players.side_of_name(name)))
        .collect();

    // drop rings whose cell is not held any more or whose holder changed side
    for (entity, flag) in flags.iter() {
        match wanted.get(&flag.cell) {
            Some(side) if *side == flag.side => {}
            _ => commands.entity(entity).despawn(),
        }
    }

    let existing: Vec<(Hex, Side)> = flags
        .iter()
        .map(|(_, flag)| (flag.cell, flag.side))
        .collect();

    // add a ring for every held cell that does not have one with this side yet
    for (cell, side) in &wanted {
        if existing.iter().any(|(c, s)| c == cell && s == side) {
            continue;
        }
        let p = HexLayout::pointy().hex_to_world_pos(*cell);
        commands.spawn((
            OwnerFlag { cell: *cell, side: *side },
            Mesh3d(model.mesh.clone()),
            MeshMaterial3d(model.material(*side)),
            Transform::from_xyz(p.x, FLAG_HEIGHT, p.y),
        ));
    }
}

/// forget every holder and remove all rings when the match ends
pub fn clear_resource_owners(
    mut commands: Commands,
    mut owners: ResMut<ResourceOwners>,
    flags: Query<Entity, With<OwnerFlag>>,
) {
    owners.0.clear();
    for entity in flags.iter() {
        commands.entity(entity).despawn();
    }
}

pub struct ResourceOwnersPlugin;

impl Plugin for ResourceOwnersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ResourceOwners>()
            .init_resource::<FlagModel>()
            .add_systems(
                Update,
                (
                    receive_resource_owners,
                    show_resource_owners.run_if(in_state(AppState::InGame)),
                )
                    .chain(),
            )
            .add_systems(OnExit(AppState::InGame), clear_resource_owners);
    }
}
