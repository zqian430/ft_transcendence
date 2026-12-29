//! a preview of the chosen card on the cell under the mouse

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use hexx::{Hex, HexLayout};

use crate::cards::{CardKind, kind_of};
use crate::game_state::{AppState, FrameSet};
use crate::map::marks::{Mark, lying_on};
use crate::mouse::HoveredCell;
use crate::selection::Selection;
use crate::units::models::{Side, UnitModels, spawn_model};

// radius of the flat area shape shown for spell cards
const AREA_RADIUS: f32 = 0.92;
// height of the area shape above the ground
const AREA_HEIGHT: f32 = 0.16;
// colour of the area shape, semi-transparent orange
const AREA_COLOR: Color = Color::srgba(1.0, 0.5, 0.05, 0.55);

// root entity of the card preview, holds the card name
#[derive(Component)]
struct Preview(String);

// shared model for the spell area shape
#[derive(Resource)]
struct AreaModel(Mark);

impl FromWorld for AreaModel {
    fn from_world(world: &mut World) -> Self {
        AreaModel(Mark::new(world, RegularPolygon::new(AREA_RADIUS, 6), AREA_COLOR))
    }
}

/// the chosen card changed: draws the new preview, or removes it when nothing is chosen
fn show_preview(
    mut commands: Commands,
    selection: Res<Selection>,
    models: Res<UnitModels>,
    asset_server: Res<AssetServer>,
    area: Res<AreaModel>,
    old: Query<(Entity, &Preview)>,
) {
    if !selection.is_changed() {
        return;
    }

    let chosen = match &*selection {
        Selection::Card(name) => Some(name),
        _ => None,
    };

    for (entity, preview) in old.iter() {
        if chosen == Some(&preview.0) {
            return;
        }
        commands.entity(entity).despawn();
    }

    let Some(name) = chosen else {
        return;
    };

    let root = match kind_of(name) {
        CardKind::Spell { radius, .. } => {
            let entity = commands.spawn((Transform::default(), Visibility::Hidden)).id();
            for offset in Hex::ZERO.range(radius) {
                let pos = HexLayout::pointy().hex_to_world_pos(offset);
                commands.entity(entity).with_child((NotShadowCaster, area.0.at(lying_on(pos, AREA_HEIGHT))));
            }
            entity
        }
        _ => spawn_model(&mut commands, &models, &asset_server, name, Side::Mine, Vec2::ZERO),
    };

    commands.entity(root).insert((
        Preview(name.clone()),
        DespawnOnExit(AppState::InGame),
        Visibility::Hidden,
    ));
}

/// the preview follows the mouse, and hides when the mouse leaves the map
fn move_preview(
    hovered: Res<HoveredCell>,
    mut previews: Query<(Ref<Preview>, &mut Transform, &mut Visibility)>,
) {
    for (preview, mut transform, mut visibility) in previews.iter_mut() {
        if !hovered.is_changed() && !preview.is_added() {
            continue;
        }

        if let Some(cell) = hovered.0 {
            let p = HexLayout::pointy().hex_to_world_pos(cell);
            transform.translation = Vec3::new(p.x, 0.0, p.y);
            *visibility = Visibility::Inherited;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}

pub struct PreviewPlugin;

impl Plugin for PreviewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AreaModel>().add_systems(
            Update,
            (show_preview, move_preview).chain().in_set(FrameSet::Show),
        );
    }
}
