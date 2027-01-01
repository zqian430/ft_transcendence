// Units on the map: 3D models for cards, shared once per kind and side.

use bevy::prelude::*;
use crate::map::models::{model, on_cell};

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

/// one material per side, in its colour
pub struct SideMaterials {
    mine: Handle<StandardMaterial>,
    teammate: Handle<StandardMaterial>,
    opponent: Handle<StandardMaterial>,
    neutral: Handle<StandardMaterial>,
}

impl SideMaterials {
    /// `material` gives the material of a colour
    pub fn new(world: &mut World, material: impl Fn(Color) -> StandardMaterial) -> Self {
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let mut add = |side: Side| materials.add(material(side.color()));
        SideMaterials {
            mine: add(Side::Mine),
            teammate: add(Side::Teammate),
            opponent: add(Side::Opponent),
            neutral: add(Side::Neutral),
        }
    }

    pub fn get(&self, side: Side) -> Handle<StandardMaterial> {
        match side {
            Side::Mine => self.mine.clone(),
            Side::Teammate => self.teammate.clone(),
            Side::Opponent => self.opponent.clone(),
            Side::Neutral => self.neutral.clone(),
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
    materials: SideMaterials,
}

impl FromWorld for UnitModels {
    fn from_world(world: &mut World) -> Self {
        let materials = SideMaterials::new(world, StandardMaterial::from);
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        UnitModels {
            archer: meshes.add(Capsule3d::new(0.2, 0.5)),
            bombo: meshes.add(Sphere::new(0.35)),
            cochonlier: meshes.add(Cuboid::new(0.55, 0.55, 0.8)),
            other: meshes.add(Cylinder::new(0.25, 0.7)),
            materials,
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
            let path = format!("buildings/{folder}/building_tower_A_{folder}");
            commands.entity(parent).with_child(model(asset_server, &path, on_cell(Vec2::ZERO)));
        }
        "Wall" => {
            let path = "buildings/neutral/wall_straight";
            commands.entity(parent).with_child(model(asset_server, path, on_cell(Vec2::ZERO)));
        }
        _ => {
            let mesh = match card {
                "Archer" => models.archer.clone(),
                "Bombo" => models.bombo.clone(),
                "Cochonlier" => models.cochonlier.clone(),
                _ => models.other.clone(),
            };
            commands.entity(parent).with_child((
                Mesh3d(mesh),
                MeshMaterial3d(models.materials.get(side)),
                Transform::from_xyz(0.0, UNIT_HEIGHT, 0.0),
            ));
        }
    }

    parent
}
