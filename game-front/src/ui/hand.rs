use bevy::prelude::*;
use bevy::picking::hover::Hovered;
use bevy::ui_widgets::Button;
use game_protocol::{GameEvent, ServerMsg};

use crate::game_state::{AppState, FrameSet};
use crate::network::FromServer;
use crate::ui::card_upgrades::CardUpgrades;
use crate::ui::shared::ui_text;

/// the cards the player can play, and their costs
#[derive(Resource, Default)]
pub struct CurrentHand {
    pub cards: Vec<String>,
    pub costs: Vec<u32>,
}

/// a card in the player's hand: its index in CurrentHand.cards
#[derive(Component)]
pub struct HandCard(pub usize);

/// the row holding the player's hand at the bottom of the screen
#[derive(Component)]
struct CardHand;

/// how big one card is on screen
const CARD_WIDTH: Val = Val::Px(126.0);
const CARD_HEIGHT: Val = Val::Px(224.0);

/// dark colour used for the cost and the card name
const DARK: Color = Color::srgb(0.1, 0.05, 0.0);

/// the cards with a picture in assets/tmp: asking for a missing file is an error in the console
const PICTURES: [&str; 5] = ["Archer", "Bombo", "Cochonlier", "Fireball", "Tower"];

/// colour of a card that has no picture yet
const CARD_BG: Color = Color::srgb(0.85, 0.78, 0.65);

/// invisible until the player chooses the card
const CARD_OUTLINE: Outline = Outline::new(Val::Px(4.0), Val::ZERO, Color::NONE);

/// replaces the hand with the one game-server just sent
fn receive_hand(
    mut messages: MessageReader<FromServer>,
    mut hand: ResMut<CurrentHand>,
) {
    for FromServer(message) in messages.read() {
        let (cards, costs) = match message {
            // without a map, the match has not started: there is no hand yet
            ServerMsg::Game(GameEvent::Snapshot { map: Some(_), hand, hand_costs, .. }) => {
                (hand, hand_costs)
            }
            ServerMsg::Game(GameEvent::NewHand { cards, costs, .. }) => (cards, costs),
            _ => continue,
        };
        hand.cards = cards.clone();
        hand.costs = costs.clone();
    }
}

/// draws the hand again, only when it or a level changed (see the plugin)
fn draw_hand(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    hand: Res<CurrentHand>,
    upgrades: Res<CardUpgrades>,
    old: Query<Entity, With<CardHand>>,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }

    commands
        .spawn((
            DespawnOnExit(AppState::InGame),
            CardHand,
            // the row covers the full width: only the cards must stop the mouse
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(20.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::FlexEnd,
                column_gap: Val::Px(12.0),
                ..default()
            },
        ))
        .with_children(|parent| {
            for (i, (name, cost)) in hand.cards.iter().zip(hand.costs.iter()).enumerate()
            {
                let mut card = parent.spawn((
                    HandCard(i),
                    Button,
                    Hovered::default(),
                    Node {
                        width: CARD_WIDTH,
                        height: CARD_HEIGHT,
                        ..default()
                    },
                    CARD_OUTLINE,
                    BackgroundColor(CARD_BG),
                ));
                if PICTURES.contains(&name.as_str()) {
                    card.insert(ImageNode::new(asset_server.load(format!("tmp/{name}.png"))));
                }
                card.with_children(|card| {
                    card.spawn((
                        ui_text(cost.to_string(), 24.0, DARK),
                        Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(12.0),
                            left: Val::Px(12.0),
                            ..default()
                        },
                    ));
                    card.spawn((
                        ui_text(format!("Lv {}", upgrades.level(name)), 16.0, DARK),
                        Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(42.0),
                            left: Val::Px(12.0),
                            ..default()
                        },
                    ));
                    card.spawn((
                        ui_text(name, 16.0, DARK),
                        TextLayout::justify(Justify::Center),
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: Val::Px(8.0),
                            left: Val::Px(0.0),
                            width: Val::Percent(100.0),
                            ..default()
                        },
                    ));
                });
            }
        });
}

pub struct HandPlugin;

impl Plugin for HandPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CurrentHand>().add_systems(
            Update,
            (
                receive_hand.in_set(FrameSet::Receive),
                // in_state again: without it, resource_changed would already have seen
                // the first hand before the map opens, and the hand would not be drawn
                draw_hand
                    .in_set(FrameSet::Show)
                    .run_if(in_state(AppState::InGame).and_then(
                        resource_changed::<CurrentHand>.or_else(resource_changed::<CardUpgrades>),
                    )),
            ),
        );
    }
}
