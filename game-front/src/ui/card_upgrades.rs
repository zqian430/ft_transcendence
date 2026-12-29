//! The levels of the cards, and the panel where the player pays to raise them.
//! The panel opens with a button: the building of the upgrades does not exist in game-server yet (#236)

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use game_protocol::{CardUpgradeState, ClientMsg, GameEvent, GameMsg, ServerMsg};

use crate::game_state::{AppState, FrameSet};
use crate::network::{FromServer, ToServer};
use crate::ui::leave_button::LeaveStep;
use crate::ui::shared::{GREY, PANEL_COLOR, PANEL_RADIUS, clock, spawn_small_button, ui_text};
use crate::ui::spectator::is_spectator;

// the prices and the highest level: same values as game-server/engine/src/constants.rs
const UNLOCK_COST: u32 = 8;
const BASE_COST: u32 = 3;
const COST_MULTIPLIER: u32 = 2;
const MAX_LEVEL: u8 = 5;

const TITLE_FONT: f32 = 20.0;
const LINE_FONT: f32 = 16.0;

/// what the player knows about the levels of their cards, as last sent by game-server
#[derive(Resource, Default)]
pub struct CardUpgrades {
    /// the player has paid once to be able to upgrade cards
    unlocked: bool,
    /// every card of the deck
    levels: Vec<(String, u8)>,
    in_progress: Option<Upgrade>,
}

/// only one card at a time
struct Upgrade {
    card: String,
    /// in seconds on the real clock
    end: f64,
}

impl CardUpgrades {
    pub fn level(&self, card: &str) -> u8 {
        self.levels.iter().find(|(name, _)| name == card).map_or(1, |(_, level)| *level)
    }
}

/// None when the card has the highest level
fn next_level_cost(level: u8) -> Option<u32> {
    (level < MAX_LEVEL).then(|| BASE_COST * COST_MULTIPLIER.pow(level as u32))
}

/// true: the panel is open. Kept from one match to the next
#[derive(Resource, Default)]
struct PanelOpen(bool);

/// holds the button that opens the panel, and the panel
#[derive(Component)]
struct UpgradesArea;

#[derive(Component)]
pub struct UpgradesPanel;

#[derive(Component)]
struct OpenButton;

/// the order this button sends
#[derive(Component)]
struct UpgradeButton(GameMsg);

/// the time left before the end of the upgrade
#[derive(Component)]
struct UpgradeTime;

fn receive_upgrades(
    mut messages: MessageReader<FromServer>,
    time: Res<Time<Real>>,
    mut upgrades: ResMut<CardUpgrades>,
) {
    let end = |seconds: u16| time.elapsed_secs_f64() + seconds as f64;
    for FromServer(message) in messages.read() {
        match message {
            // at the start, and after a reload of the page
            ServerMsg::Game(GameEvent::Snapshot { card_upgrades, .. }) => {
                let in_progress = card_upgrades.in_progress.as_ref();
                *upgrades = CardUpgrades {
                    unlocked: card_upgrades.unlocked,
                    levels: card_upgrades.levels.clone(),
                    in_progress: in_progress.map(|CardUpgradeState { card, remaining_secs, .. }| {
                        Upgrade { card: card.clone(), end: end(*remaining_secs) }
                    }),
                };
            }
            ServerMsg::Game(GameEvent::CardUpgradeUnlocked {}) => upgrades.unlocked = true,
            ServerMsg::Game(GameEvent::CardUpgradeStarted { card, duration, .. }) => {
                upgrades.in_progress = Some(Upgrade { card: card.clone(), end: end(*duration) });
            }
            ServerMsg::Game(GameEvent::CardUpgraded { card, level, .. }) => {
                upgrades.in_progress = None;
                for (name, old) in &mut upgrades.levels {
                    if name == card {
                        *old = *level;
                    }
                }
            }
            _ => {}
        }
    }
}

/// in the corner, on the left of the hand
fn upgrades_ui(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(AppState::InGame),
        UpgradesArea,
        // in a small window, the panel is in front of the hand
        GlobalZIndex(1),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(16.0),
            bottom: Val::Px(20.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexStart,
            row_gap: Val::Px(8.0),
            ..default()
        },
    ));
}

/// draws the button and the panel again when something changes, nothing for an eliminated player
fn update_upgrades(
    mut commands: Commands,
    upgrades: Res<CardUpgrades>,
    open: Res<PanelOpen>,
    step: Res<LeaveStep>,
    area: Single<(Entity, Ref<UpgradesArea>)>,
    mut was_spectator: Local<bool>,
) {
    let (entity, marker) = &*area;
    let spectator = is_spectator(step);
    let changed = upgrades.is_changed() || open.is_changed() || spectator != *was_spectator;
    if !changed && !marker.is_added() {
        return;
    }
    *was_spectator = spectator;
    commands.entity(*entity).despawn_children();
    if spectator {
        return;
    }
    commands.entity(*entity).with_children(|area| {
        if open.0 {
            spawn_panel(area, &upgrades);
        }
        spawn_small_button(area, OpenButton, if open.0 { "Close" } else { "Upgrades" });
    });
}

fn spawn_panel(area: &mut ChildSpawnerCommands, upgrades: &CardUpgrades) {
    area.spawn((
        UpgradesPanel,
        Hovered::default(),
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
            border_radius: BorderRadius::all(PANEL_RADIUS),
            ..default()
        },
        BackgroundColor(PANEL_COLOR),
    ))
    .with_children(|panel| {
        panel.spawn(ui_text("Card upgrades", TITLE_FONT, Color::WHITE));
        if upgrades.unlocked {
            for (card, level) in &upgrades.levels {
                spawn_card(panel, card, *level, upgrades.in_progress.as_ref());
            }
        } else {
            let order = UpgradeButton(GameMsg::UnlockCardUpgrade {});
            spawn_small_button(panel, order, &format!("Unlock for {UNLOCK_COST} glucide"));
        }
    });
}

/// the name of the card, its level, then the price of the next one or the time left
fn spawn_card(panel: &mut ChildSpawnerCommands, card: &str, level: u8, in_progress: Option<&Upgrade>) {
    panel
        .spawn((
            Pickable::IGNORE,
            Node {
                // the same height with and without a button
                height: Val::Px(26.0),
                align_items: AlignItems::Center,
                column_gap: Val::Px(12.0),
                ..default()
            },
        ))
        .with_children(|line| {
            line.spawn(ui_text(card, LINE_FONT, Color::WHITE));
            line.spawn((
                ui_text(format!("Lv {level}"), LINE_FONT, GREY),
                // pushed to the right: the levels are aligned under each other
                Node { margin: UiRect::left(Val::Auto), ..default() },
            ));
            line.spawn((
                Pickable::IGNORE,
                Node { width: Val::Px(120.0), justify_content: JustifyContent::FlexEnd, ..default() },
            ))
            .with_children(|action| match (next_level_cost(level), in_progress) {
                (_, Some(upgrade)) if upgrade.card == card => {
                    action.spawn((UpgradeTime, ui_text("", LINE_FONT, Color::WHITE)));
                }
                (None, _) => {
                    action.spawn(ui_text("Max", LINE_FONT, GREY));
                }
                // game-server refuses a second upgrade: the price only
                (Some(cost), Some(_)) => {
                    action.spawn(ui_text(cost.to_string(), LINE_FONT, GREY));
                }
                (Some(cost), None) => {
                    let order = UpgradeButton(GameMsg::UpgradeCard { card: card.to_string() });
                    spawn_small_button(action, order, &format!("Upgrade {cost}"));
                }
            });
        });
}

fn update_time(
    time: Res<Time<Real>>,
    upgrades: Res<CardUpgrades>,
    mut texts: Query<&mut Text, With<UpgradeTime>>,
) {
    let Some(upgrade) = &upgrades.in_progress else {
        return;
    };
    let left = clock((upgrade.end - time.elapsed_secs_f64()).max(0.0).ceil() as u64);
    for mut text in &mut texts {
        if text.0 != left {
            text.0.clone_from(&left);
        }
    }
}

fn click(
    event: On<Activate>,
    open_buttons: Query<(), With<OpenButton>>,
    upgrade_buttons: Query<&UpgradeButton>,
    mut open: ResMut<PanelOpen>,
    mut orders: MessageWriter<ToServer>,
) {
    if open_buttons.contains(event.entity) {
        open.0 = !open.0;
    } else if let Ok(UpgradeButton(order)) = upgrade_buttons.get(event.entity) {
        orders.write(ToServer(ClientMsg::Game(order.clone())));
    }
}

pub struct CardUpgradesPlugin;

impl Plugin for CardUpgradesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CardUpgrades>()
            .init_resource::<PanelOpen>()
            .add_systems(OnEnter(AppState::InGame), upgrades_ui)
            .add_systems(
                Update,
                (
                    receive_upgrades.in_set(FrameSet::Receive),
                    (update_upgrades, update_time).chain().in_set(FrameSet::Show),
                ),
            )
            .add_observer(click);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_level_costs_more_until_the_last_one() {
        let costs: Vec<_> = (1..=MAX_LEVEL).map(next_level_cost).collect();
        assert_eq!(costs, [Some(6), Some(12), Some(24), Some(48), None]);
    }
}
