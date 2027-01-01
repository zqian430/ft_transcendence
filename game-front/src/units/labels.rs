// Name, health bar, health number and buffs above every unit and building on the map.

use bevy::prelude::*;

use crate::camera::ortho_cam::OrthoCam;
use crate::game_state::{AppState, FrameSet};
use crate::ui::shared::ui_text;
use crate::units::buffs::buff_rows;
use crate::units::deployed::{Deployed, move_units};
use crate::units::models::Side;

/// width of one label row above a unit
const LABEL_WIDTH: f32 = 48.0;
/// how far above the unit's feet the label floats
const LABEL_HEIGHT: f32 = 1.6;
/// height of the filled health bar
const BAR_HEIGHT: f32 = 6.0;
const LABEL_FONT: f32 = 12.0;

/// root node of a label: follows its unit on screen; holds the unit's entity
#[derive(Component)]
struct UnitLabel(Entity);

/// the filled part of a health bar; holds the unit's entity
#[derive(Component)]
struct HealthBar(Entity);

/// the health number text; holds the unit's entity
#[derive(Component)]
struct HealthText(Entity);

/// creates the label nodes for every newly deployed unit or building
fn spawn_labels(
    mut commands: Commands,
    new: Query<(Entity, &Deployed), Added<Deployed>>,
) {
    for (unit_entity, deployed) in &new {
        commands
            .spawn((
                DespawnOnExit(AppState::InGame),
                UnitLabel(unit_entity),
                Visibility::Hidden,
                GlobalZIndex(-1),
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(LABEL_WIDTH),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ))
            .with_children(|parent| {
                // only other players' units show an owner name
                if deployed.side != Side::Mine
                    && let Some(owner) = &deployed.owner
                {
                    parent.spawn(ui_text(owner.clone(), LABEL_FONT, Color::WHITE));
                }
                // dark background of the bar
                parent
                    .spawn((
                        Pickable::IGNORE,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(BAR_HEIGHT),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            HealthBar(unit_entity),
                            Pickable::IGNORE,
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                ..default()
                            },
                            BackgroundColor(deployed.side.color()),
                        ));
                    });
                // health number
                parent.spawn((
                    HealthText(unit_entity),
                    ui_text(deployed.health.to_string(), LABEL_FONT, Color::WHITE),
                ));
                parent.spawn(buff_rows(unit_entity));
            });
    }
}

/// moves each label above its unit and refreshes the bar and the number
fn update_labels(
    mut commands: Commands,
    camera: Single<(&Camera, &GlobalTransform), With<OrthoCam>>,
    units: Query<(Ref<Deployed>, &Transform)>,
    mut labels: Query<(Entity, &UnitLabel, &mut Node, &mut Visibility)>,
    mut bars: Query<(&HealthBar, &mut Node), Without<UnitLabel>>,
    mut texts: Query<(&HealthText, &mut Text)>,
) {
    let (camera, camera_transform) = camera.into_inner();

    for (label_entity, UnitLabel(unit_entity), mut node, mut visibility) in &mut labels {
        // the unit disappeared: remove the whole label, children go with it
        let Ok((_, transform)) = units.get(*unit_entity) else {
            commands.entity(label_entity).despawn();
            continue;
        };

        let screen = camera.world_to_viewport(
            camera_transform,
            transform.translation + Vec3::Y * LABEL_HEIGHT,
        );

        match screen {
            Ok(pos) => {
                let left = Val::Px(pos.x - LABEL_WIDTH / 2.0);
                let top = Val::Px(pos.y);
                if node.left != left {
                    node.left = left;
                }
                if node.top != top {
                    node.top = top;
                }
                if *visibility != Visibility::Inherited {
                    *visibility = Visibility::Inherited;
                }
            }
            Err(_) => {
                if *visibility != Visibility::Hidden {
                    *visibility = Visibility::Hidden;
                }
            }
        }
    }

    // bar width and number only change when the unit changed
    for (HealthBar(unit_entity), mut bar_node) in &mut bars {
        let Ok((deployed, _transform)) = units.get(*unit_entity) else {
            continue;
        };
        if !deployed.is_changed() {
            continue;
        }
        let width = Val::Percent(
            100.0 * deployed.health as f32 / deployed.max_health.max(1) as f32,
        );
        if bar_node.width != width {
            bar_node.width = width;
        }
    }

    for (HealthText(unit_entity), mut text) in &mut texts {
        let Ok((deployed, _transform)) = units.get(*unit_entity) else {
            continue;
        };
        if !deployed.is_changed() {
            continue;
        }
        text.0 = deployed.health.to_string();
    }
}

pub struct LabelsPlugin;

impl Plugin for LabelsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (spawn_labels, update_labels).chain().after(move_units).in_set(FrameSet::Show),
        );
    }
}
