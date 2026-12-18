use bevy::prelude::*;

use crate::parse_map::CurrentHand;

#[derive(Component)]
pub struct InGameUi;

#[derive(Component)]
pub struct CardHand;

pub fn in_game_ui(mut commands: Commands) {
    commands.spawn((
        Text::new("i'm in game"),
        TextFont::from_font_size(32.0),
        TextColor::WHITE,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(90.0),
            left: Val::Percent(5.0),
            ..default()
        },
        InGameUi,
    ));
}

pub fn despawn_in_game_ui(mut commands: Commands, query: Query<Entity, With<InGameUi>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

pub fn draw_card(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    hand: Res<CurrentHand>,
) {
    commands
        .spawn((
            InGameUi,
            CardHand,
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
            for (name, cost) in hand.cards.iter().zip(hand.costs.iter()) {
                let texture = asset_server.load(format!("tmp/{name}.png"));

                parent
                    .spawn((
                        ImageNode::new(texture),
                        Node {
                            width: Val::Px(126.0),
                            height: Val::Px(224.0),
                            ..default()
                        },
                    ))
                    .with_children(|card| {
                        card.spawn((
                            Text::new(cost.to_string()),
                            TextFont::from_font_size(24.0),
                            TextColor(Color::srgb(0.1, 0.05, 0.0)),
                            Node {
                                position_type: PositionType::Absolute,
                                top: Val::Px(12.0),
                                left: Val::Px(12.0),
                                ..default()
                            },
                        ));
                    });
            }
        });
}
