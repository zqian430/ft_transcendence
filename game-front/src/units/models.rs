// Units on the map: 3D models for cards, shared once per kind and side.

use bevy::prelude::*;
use crate::map::hex::TILE_SCALE;

// The server only sends the name of the card, not whether it is a unit or a building.
pub const BUILDINGS: [&str; 3] = ["Base", "Tower", "Wall"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Mine,
    Teammate,
    Opponent,
    Neutral,
}

impl Side {
    pub fn color(self) -> Color {
        match self {
            Side::Mine => Color::srgb(0.2, 0.45, 0.95),
            Side::Teammate => Color::srgb(0.25, 0.75, 0.35),
            Side::Opponent => Color::srgb(0.9, 0.25, 0.2),
            Side::Neutral => Color::srgb(0.9, 0.8, 0.3),
        }
    }

    // KayKit colour folder names, used to pick the right gltf asset.
    fn folder(self) -> &'static str {
        match self {
            Side::Mine => "blue",
            Side::Teammate => "green",
            Side::Opponent => "red",
            Side::Neutral => "yellow",
        }
    }
}

// Simple shapes until the units have real 3D models. Each mesh and each
// material is created once here and cloned as a handle, so Bevy merges
// identical draws.
#[derive(Resource)]
pub struct UnitModels {
    archer: Handle<Mesh>,
    bombo: Handle<Mesh>,
    cochonlier: Handle<Mesh>,
    other: Handle<Mesh>,
    mine: Handle<StandardMaterial>,
    teammate: Handle<StandardMaterial>,
    opponent: Handle<StandardMaterial>,
    neutral: Handle<StandardMaterial>,
}

impl FromWorld for UnitModels {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let archer = meshes.add(Capsule3d::new(0.2, 0.5));
        let bombo = meshes.add(Sphere::new(0.35));
        let cochonlier = meshes.add(Cuboid::new(0.55, 0.55, 0.8));
        let other = meshes.add(Cylinder::new(0.25, 0.7));
        drop(meshes);

        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let mine = materials.add(StandardMaterial::from(Side::Mine.color()));
        let teammate = materials.add(StandardMaterial::from(Side::Teammate.color()));
        let opponent = materials.add(StandardMaterial::from(Side::Opponent.color()));
        let neutral = materials.add(StandardMaterial::from(Side::Neutral.color()));
        drop(materials);

        UnitModels {
            archer,
            bombo,
            cochonlier,
            other,
            mine,
            teammate,
            opponent,
            neutral,
        }
    }
}

// Height of a unit shape's centre above the ground.
const UNIT_HEIGHT: f32 = 0.5;

// Spawns a parent entity at the given map position with the card's model as a
// child (so the model can sit above the ground). Returns the parent entity.
pub fn spawn_model(
    commands: &mut Commands,
    models: &UnitModels,
    asset_server: &AssetServer,
    card: &str,
    side: Side,
    position: Vec2,
) -> Entity {
    let parent = commands
        .spawn((
            Transform::from_xyz(position.x, 0.0, position.y),
            Visibility::default(),
        ))
        .id();

    match card {
        "Base" => {
            // The castle is already drawn with the map, nothing to add.
        }
        "Tower" => {
            let folder = side.folder();
            let path = format!(
                "KayKit_Medieval/Assets/gltf/buildings/{folder}/building_tower_A_{folder}.gltf"
            );
            commands.entity(parent).with_child(building(asset_server, path));
        }
        "Wall" => {
            let path = "KayKit_Medieval/Assets/gltf/buildings/neutral/wall_straight.gltf";
            commands.entity(parent).with_child(building(asset_server, path.to_string()));
        }
        _ => {
            let mesh = match card {
                "Archer" => models.archer.clone(),
                "Bombo" => models.bombo.clone(),
                "Cochonlier" => models.cochonlier.clone(),
                _ => models.other.clone(),
            };
            let material = match side {
                Side::Mine => models.mine.clone(),
                Side::Teammate => models.teammate.clone(),
                Side::Opponent => models.opponent.clone(),
                Side::Neutral => models.neutral.clone(),
            };
            commands.entity(parent).with_child((
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::from_xyz(0.0, UNIT_HEIGHT, 0.0),
            ));
        }
    }

    parent
}

fn building(asset_server: &AssetServer, path: String) -> impl Bundle {
    (
        WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(path))),
        Transform::from_scale(Vec3::splat(TILE_SCALE)),
    )
}
