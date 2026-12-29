//! the start of a match: the player chooses an element, and cannot change it afterwards

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use game_protocol::{ClientMsg, Element, GameMsg};

use crate::game_state::AppState;
use crate::network::ToServer;
use crate::ui::shared::{centered_column, ui_text};

/// element, name, effects on the cards (game-server/engine/src/constants.rs), colour
const ELEMENTS: [(Element, &str, &str, Color); 4] = [
    (Element::Fire, "Fire", "More damage\nCards cost more", Color::srgb(0.75, 0.2, 0.1)),
    (Element::Water, "Water", "Cards cost less\nLess protection", Color::srgb(0.1, 0.35, 0.75)),
    (Element::Earth, "Earth", "More protection\nSlower units", Color::srgb(0.4, 0.3, 0.15)),
    (Element::Air, "Air", "Faster units\nLess damage", Color::srgb(0.3, 0.5, 0.55)),
];

/// the colour of an element, the same everywhere in the game
pub fn color_of(element: Element) -> Color {
    ELEMENTS.iter().find(|(other, ..)| *other == element).map_or(Color::WHITE, |(.., color)| *color)
}

#[derive(Component)]
struct ElementUi;

#[derive(Component)]
struct ElementButton(Element);

fn element_ui(mut commands: Commands) {
    commands
        .spawn((ElementUi, DespawnOnExit(AppState::ChooseElement), centered_column()))
        .with_children(|screen| {
            screen.spawn(ui_text("Choose your element", 32.0, Color::WHITE));
            screen
                .spawn(Node {
                    // two lines of two on a small screen
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(12.0),
                    row_gap: Val::Px(12.0),
                    ..default()
                })
                .with_children(|row| {
                    for (element, name, effects, color) in ELEMENTS {
                        spawn_element(row, element, name, effects, color);
                    }
                });
        });
}

fn spawn_element(row: &mut ChildSpawnerCommands, element: Element, name: &str, effects: &str, color: Color) {
    row.spawn((
        ElementButton(element),
        Button,
        Hovered::default(),
        Node {
            width: Val::Px(220.0),
            padding: UiRect::all(Val::Px(16.0)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(8.0),
            ..default()
        },
        BackgroundColor(color),
    ))
    .with_children(|button| {
        for (text, size) in [(name, 32.0), (effects, 18.0)] {
            button.spawn((
                ui_text(text, size, Color::WHITE),
                TextLayout::justify(Justify::Center),
            ));
        }
    });
}

/// sends the choice: game-server answers with the map, which starts the match
fn choose_element(
    event: On<Activate>,
    mut commands: Commands,
    buttons: Query<&ElementButton>,
    screens: Query<Entity, With<ElementUi>>,
    mut orders: MessageWriter<ToServer>,
) {
    let Ok(ElementButton(element)) = buttons.get(event.entity) else {
        return;
    };
    orders.write(ToServer(ClientMsg::Game(GameMsg::ChoseElement { element: *element })));
    // only one choice: a second click would be an error
    for screen in &screens {
        commands.entity(screen).despawn();
    }
}

pub struct ElementScreenPlugin;

impl Plugin for ElementScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::ChooseElement), element_ui).add_observer(choose_element);
    }
}
