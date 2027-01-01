//! What the player pays for during the match: one button and one panel for the upgrades of the cards,
//! one button and one panel for the effects.
//! The panels open with buttons: their two buildings do not exist in game-server yet (#236)

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use game_protocol::{ClientMsg, GameMsg};

use crate::game_state::{AppState, FrameSet};
use crate::network::ToServer;
use crate::ui::card_upgrades::{CardUpgrades, spawn_card_upgrades};
use crate::ui::effects::{Effects, spawn_effects};
use crate::ui::leave_button::LeaveStep;
use crate::ui::shared::{GREY, PANEL_COLOR, PANEL_RADIUS, clock, spawn_small_button, ui_text};
use crate::ui::spectator::is_spectator;

const TITLE_FONT: f32 = 20.0;
const LINE_FONT: f32 = 16.0;

#[derive(Clone, Copy, PartialEq)]
enum Shop {
    Cards,
    Effects,
}

/// one panel at a time, to keep the map visible. Kept from one match to the next
#[derive(Resource, Default)]
struct OpenShop(Option<Shop>);

/// holds the buttons that open the panels, and the open panel
#[derive(Component)]
struct ShopArea;

#[derive(Component)]
pub struct ShopPanel;

#[derive(Component)]
struct OpenButton(Shop);

/// the order this button sends
#[derive(Component)]
struct BuyButton(GameMsg);

/// shows the time left before this moment, in seconds on the real clock
#[derive(Component)]
struct TimeLeft(f64);

/// what is at the end of a line of a panel
pub enum Offer {
    /// a button: its label, and the order it sends
    Buy(String, GameMsg),
    /// the player cannot buy it now
    Unavailable(String),
    /// already paid, ready at this moment (in seconds on the real clock)
    InProgress(f64),
}

/// in the corner, on the left of the hand
fn shop_ui(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(AppState::InGame),
        ShopArea,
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

/// draws the buttons and the panel again when something changes, nothing for an eliminated player
fn update_shop(
    mut commands: Commands,
    upgrades: Res<CardUpgrades>,
    effects: Res<Effects>,
    open: Res<OpenShop>,
    step: Res<LeaveStep>,
    area: Single<(Entity, Ref<ShopArea>)>,
    mut was_spectator: Local<bool>,
) {
    let (entity, marker) = &*area;
    let spectator = is_spectator(step);
    let changed = upgrades.is_changed()
        || effects.is_changed()
        || open.is_changed()
        || spectator != *was_spectator;
    if !changed && !marker.is_added() {
        return;
    }
    *was_spectator = spectator;
    commands.entity(*entity).despawn_children();
    if spectator {
        return;
    }
    commands.entity(*entity).with_children(|area| {
        match open.0 {
            Some(Shop::Cards) => {
                spawn_panel(area, "Card upgrades", |panel| spawn_card_upgrades(panel, &upgrades));
            }
            Some(Shop::Effects) => {
                spawn_panel(area, "Effects", |panel| spawn_effects(panel, &effects));
            }
            None => {}
        }
        area.spawn((Pickable::IGNORE, Node { column_gap: Val::Px(8.0), ..default() }))
            .with_children(|buttons| {
                for (shop, label) in [(Shop::Cards, "Upgrades"), (Shop::Effects, "Effects")] {
                    let label = if open.0 == Some(shop) { "Close" } else { label };
                    spawn_small_button(buttons, OpenButton(shop), label);
                }
            });
    });
}

fn spawn_panel(
    area: &mut ChildSpawnerCommands,
    title: &str,
    content: impl FnOnce(&mut ChildSpawnerCommands),
) {
    area.spawn((
        ShopPanel,
        Hovered::default(),
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
            border_radius: BorderRadius::all(PANEL_RADIUS),
            ..default()
        },
        // opaque: it can be in front of the cards
        BackgroundColor(PANEL_COLOR.with_alpha(1.0)),
    ))
    .with_children(|panel| {
        panel.spawn(ui_text(title, TITLE_FONT, Color::WHITE));
        content(panel);
    });
}

/// the only button of a panel the player has not unlocked yet
pub fn spawn_unlock(panel: &mut ChildSpawnerCommands, cost: u32, order: GameMsg) {
    // in a row: the button is as wide as its text, not as the panel
    panel.spawn((Pickable::IGNORE, Node::default())).with_children(|row| {
        spawn_small_button(row, BuyButton(order), &format!("Unlock for {cost} glucide"));
    });
}

/// the name, a detail in grey, then the offer. `indent`: how far the name is from the left
pub fn spawn_line(
    panel: &mut ChildSpawnerCommands,
    indent: Val,
    name: &str,
    detail: String,
    offer: Offer,
) {
    panel
        .spawn((
            Pickable::IGNORE,
            Node {
                // the same height with and without a button
                height: Val::Px(26.0),
                align_items: AlignItems::Center,
                column_gap: Val::Px(12.0),
                padding: UiRect::left(indent),
                ..default()
            },
        ))
        .with_children(|line| {
            line.spawn(ui_text(name, LINE_FONT, Color::WHITE));
            line.spawn((
                ui_text(detail, LINE_FONT, GREY),
                // pushed to the right: the details are aligned under each other
                Node { margin: UiRect::left(Val::Auto), ..default() },
            ));
            line.spawn((
                Pickable::IGNORE,
                Node { width: Val::Px(80.0), justify_content: JustifyContent::FlexEnd, ..default() },
            ))
            .with_children(|end| match offer {
                Offer::Buy(label, order) => spawn_small_button(end, BuyButton(order), &label),
                Offer::Unavailable(text) => {
                    end.spawn(ui_text(text, LINE_FONT, GREY));
                }
                Offer::InProgress(moment) => {
                    end.spawn((TimeLeft(moment), ui_text("", LINE_FONT, Color::WHITE)));
                }
            });
        });
}

fn update_time(time: Res<Time<Real>>, mut texts: Query<(&TimeLeft, &mut Text)>) {
    for (TimeLeft(end), mut text) in &mut texts {
        let left = clock((end - time.elapsed_secs_f64()).max(0.0).ceil() as u64);
        if text.0 != left {
            text.0 = left;
        }
    }
}

fn click(
    event: On<Activate>,
    open_buttons: Query<&OpenButton>,
    buy_buttons: Query<&BuyButton>,
    mut open: ResMut<OpenShop>,
    mut orders: MessageWriter<ToServer>,
) {
    if let Ok(OpenButton(shop)) = open_buttons.get(event.entity) {
        open.0 = if open.0 == Some(*shop) { None } else { Some(*shop) };
    } else if let Ok(BuyButton(order)) = buy_buttons.get(event.entity) {
        orders.write(ToServer(ClientMsg::Game(order.clone())));
    }
}

pub struct ShopPlugin;

impl Plugin for ShopPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OpenShop>()
            .add_systems(OnEnter(AppState::InGame), shop_ui)
            .add_systems(Update, (update_shop, update_time).chain().in_set(FrameSet::Show))
            .add_observer(click);
    }
}
