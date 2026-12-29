//! the chat of the match: Enter opens the text field, Enter again sends the message.
//! "@name hello" is a private message, everything else is read by everybody

use std::collections::VecDeque;

use bevy::input_focus::tab_navigation::TabIndex;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::{EditableText, EditableTextSystems, LineBreak, TextCursorStyle};
use bevy::ui_widgets::TextInput;
use game_protocol::{ChatEvent, ChatMsg, ClientMsg, ServerMsg};

use crate::game_state::{AppState, FrameSet};
use crate::network::{FromServer, ToServer};
use crate::ui::leave_button::LeaveStep;
use crate::ui::shared::{GREY, PANEL_COLOR, PANEL_RADIUS, ui_text};
use crate::ui::spectator::is_spectator;

/// game-server refuses longer messages (CHAT_MAX_LEN)
const MAX_CHARACTERS: usize = 200;
/// older messages are forgotten
const MAX_LINES: usize = 30;

/// the default font of Bevy has no accents: this is the same one, complete
const FONT: &str = "fonts/FiraMono-Medium.ttf";
const FONT_SIZE: f32 = 16.0;
const PRIVATE_COLOR: Color = Color::srgb(0.9, 0.65, 1.0);

const HINT: &str = "Enter: write, @name: private message";
const SPECTATOR_HINT: &str = "An eliminated player cannot write";

/// the messages of the match, the newest last
#[derive(Resource, Default)]
pub struct Chat {
    lines: VecDeque<ChatLine>,
}

struct ChatLine {
    text: String,
    private: bool,
}

impl Chat {
    fn add(&mut self, text: String, private: bool) {
        if self.lines.len() == MAX_LINES {
            self.lines.pop_front();
        }
        self.lines.push_back(ChatLine { text, private });
    }
}

#[derive(Component)]
pub struct ChatPanel;

#[derive(Component)]
struct ChatLines;

#[derive(Component)]
pub struct ChatField;

#[derive(Component)]
struct ChatHint;

/// run condition: the keys write in the chat, they must not control the game.
/// Still true one frame after: the Escape that leaves the field does nothing else
pub fn is_typing(
    focus: Res<InputFocus>,
    fields: Query<(), With<ChatField>>,
    mut before: Local<bool>,
) -> bool {
    let now = focus.get().is_some_and(|entity| fields.contains(entity));
    let typing = now || *before;
    *before = now;
    typing
}

/// run condition: the mouse is on the chat, it must not move the map behind
pub fn is_mouse_on_chat(panel: Query<&Hovered, With<ChatPanel>>) -> bool {
    panel.iter().any(|hovered| hovered.get())
}

fn receive_chat(mut messages: MessageReader<FromServer>, mut chat: ResMut<Chat>) {
    for FromServer(message) in messages.read() {
        match message {
            ServerMsg::Chat(ChatEvent::Global { from, text }) => {
                chat.add(format!("{from}: {text}"), false);
            }
            ServerMsg::Chat(ChatEvent::Private { from, text }) => {
                chat.add(format!("From {from}: {text}"), true);
            }
            _ => {}
        }
    }
}

fn chat_font(asset_server: &AssetServer) -> TextFont {
    TextFont::from_font_size(FONT_SIZE).with_font(asset_server.load(FONT))
}

/// on the right, between the "Surrender" button and the hand
fn chat_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            DespawnOnExit(AppState::InGame),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(64.0),
                right: Val::Px(12.0),
                bottom: Val::Px(260.0),
                width: Val::Px(320.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::FlexEnd,
                ..default()
            },
        ))
        .with_children(|area| {
            area.spawn((
                ChatPanel,
                Hovered::default(),
                Node {
                    padding: UiRect::all(Val::Px(8.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    border_radius: BorderRadius::all(PANEL_RADIUS),
                    // lets the panel be smaller than its content in a low window
                    min_height: Val::Px(0.0),
                    ..default()
                },
                BackgroundColor(PANEL_COLOR),
            ))
            .with_children(|panel| spawn_chat(panel, &asset_server));
        });
}

/// the messages, the text field, then a line of help
fn spawn_chat(panel: &mut ChildSpawnerCommands, asset_server: &AssetServer) {
    panel.spawn((
        ChatLines,
        Pickable::IGNORE,
        Node {
            // smaller in a low window: the field always stays visible
            height: Val::Px(160.0),
            min_height: Val::Px(0.0),
            flex_direction: FlexDirection::Column,
            // the newest message is at the bottom, the oldest ones are cut at the top
            justify_content: JustifyContent::FlexEnd,
            overflow: Overflow::clip(),
            ..default()
        },
    ));
    panel.spawn((
        ChatField,
        TextInput,
        EditableText { max_characters: Some(MAX_CHARACTERS), ..default() },
        TextLayout::no_wrap(),
        chat_font(asset_server),
        TextCursorStyle { color: Color::WHITE, ..default() },
        // a click only gives the keyboard to an entity with a TabIndex
        TabIndex(0),
        Node {
            flex_shrink: 0.0,
            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        },
        BorderColor::all(GREY),
        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.1)),
    ));
    panel.spawn((
        ChatHint,
        ui_text(HINT, 12.0, GREY),
        Node { flex_shrink: 0.0, ..default() },
    ));
}

/// writes the messages again when there is a new one, or when the panel has just been spawned
fn update_chat(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    chat: Res<Chat>,
    panel: Single<(Entity, Ref<ChatLines>)>,
) {
    let (entity, marker) = &*panel;
    if !chat.is_changed() && !marker.is_added() {
        return;
    }
    commands.entity(*entity).despawn_children().with_children(|list| {
        for line in &chat.lines {
            list.spawn((
                Pickable::IGNORE,
                Text::new(&line.text),
                chat_font(&asset_server),
                TextColor(if line.private { PRIVATE_COLOR } else { Color::WHITE }),
                // a very long word must not leave the panel
                TextLayout::linebreak(LineBreak::WordOrCharacter),
                // without it, the lines are squeezed to fit in the panel
                Node { flex_shrink: 0.0, ..default() },
            ));
        }
    });
}

/// Enter goes in the field, then sends what is written and gives the keys back to the game
fn write_message(
    keys: Res<ButtonInput<KeyCode>>,
    mut focus: ResMut<InputFocus>,
    field: Single<(Entity, &mut EditableText), With<ChatField>>,
    mut chat: ResMut<Chat>,
    mut orders: MessageWriter<ToServer>,
) {
    if !keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        return;
    }
    let (entity, mut field) = field.into_inner();
    if focus.get() != Some(entity) {
        focus.set(entity, FocusCause::Navigated);
        return;
    }
    // this Enter chooses a character (Japanese, Chinese...), it does not send
    if field.is_composing() {
        return;
    }
    let written = field.value().to_string();
    if let Some(message) = parse_message(&written) {
        // game-server does not send our own messages back
        match &message {
            ChatMsg::Global { text } => chat.add(format!("You: {text}"), false),
            ChatMsg::Private { to, text } => chat.add(format!("To {to}: {text}"), true),
        }
        orders.write(ToServer(ClientMsg::Chat(message)));
    }
    field.clear();
    focus.clear();
}

/// None when there is nothing to send
fn parse_message(written: &str) -> Option<ChatMsg> {
    let written = written.trim();
    if let Some(private) = written.strip_prefix('@') {
        // a username has no space
        let (to, text) = private.split_once(' ')?;
        return Some(ChatMsg::Private { to: to.to_string(), text: text.trim().to_string() });
    }
    (!written.is_empty()).then(|| ChatMsg::Global { text: written.to_string() })
}

/// an eliminated player reads the chat but cannot write: game-server refuses their messages
fn close_chat_field(
    step: Res<LeaveStep>,
    mut focus: ResMut<InputFocus>,
    field: Single<(Entity, &mut Node), With<ChatField>>,
    mut hint: Single<&mut Text, With<ChatHint>>,
) {
    let (entity, mut node) = field.into_inner();
    if !is_spectator(step) || node.display == Display::None {
        return;
    }
    node.display = Display::None;
    hint.0 = SPECTATOR_HINT.to_string();
    if focus.get() == Some(entity) {
        focus.clear();
    }
}

pub struct ChatPlugin;

impl Plugin for ChatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Chat>()
            .add_systems(OnEnter(AppState::InGame), chat_ui)
            .add_systems(
                Update,
                (
                    receive_chat.in_set(FrameSet::Receive),
                    (close_chat_field, update_chat).chain().in_set(FrameSet::Show),
                ),
            )
            .add_systems(
                PostUpdate,
                // after the last letters are written in the field
                write_message
                    .after(EditableTextSystems)
                    .run_if(in_state(AppState::InGame).and_then(not(is_spectator))),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_is_global_by_default() {
        let message = parse_message("  hello @bob ");
        assert!(matches!(message, Some(ChatMsg::Global { text }) if text == "hello @bob"));
    }

    #[test]
    fn a_name_makes_it_private() {
        let message = parse_message("@bob  hello you");
        assert!(
            matches!(message, Some(ChatMsg::Private { to, text }) if to == "bob" && text == "hello you")
        );
    }

    #[test]
    fn nothing_to_send() {
        for written in ["", "   ", "@bob", "@bob  "] {
            assert!(parse_message(written).is_none());
        }
    }
}
