//! The random events of the match: the warning before one happens, and how long the glucide boost
//! lasts. What happens at that moment is in the announcements.
//! The boosts of the player who destroyed a base are shown in the same way

use std::borrow::Cow;

use bevy::prelude::*;
use game_protocol::{
    GameEvent, ProductionBoost, ServerMsg, SpecialGameEvent, SpecialGameEventKind,
};

use crate::game_state::{AppState, FrameSet};
use crate::network::FromServer;
use crate::ui::shared::{GREY, PANEL_COLOR, PANEL_RADIUS, clock, ui_text};

/// fits between the list of players and the chat on a small screen
const CARD_WIDTH: Val = Val::Px(290.0);
const TRACK_COLOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.15);

/// a period of time, in seconds on the real clock
#[derive(Component, Clone, Copy)]
struct Period {
    end: f64,
    duration: f64,
}

impl Period {
    fn new(now: f64, seconds: impl Into<f64>) -> Self {
        let duration = seconds.into();
        Self { end: now + duration, duration }
    }

    fn left(&self, now: f64) -> f64 {
        (self.end - now).max(0.0)
    }
}

#[derive(Resource, Default)]
struct SpecialEvents {
    /// the event the server has announced, and the time before it happens
    incoming: Option<(SpecialGameEventKind, Period)>,
    boost: Option<Period>,
    /// one for each base the player has destroyed: how much their production is multiplied
    base_boosts: Vec<(f32, Period)>,
}

/// how the player recognizes an event
struct Style {
    name: Cow<'static, str>,
    /// what it does
    effect: &'static str,
    color: Color,
}

fn style(kind: SpecialGameEventKind) -> Style {
    let (name, effect, color) = match kind {
        SpecialGameEventKind::RobberGoblin => {
            ("Robber Goblin", "Appears in the middle of the map", Color::srgb(0.5, 0.85, 0.4))
        }
        SpecialGameEventKind::PicoloDeleteCard => {
            ("Picolo", "Everyone replaces some cards", Color::srgb(0.75, 0.55, 1.0))
        }
        SpecialGameEventKind::CarbsBoost => {
            ("Glucide boost", "Everyone gains glucide faster", Color::srgb(1.0, 0.8, 0.3))
        }
        SpecialGameEventKind::Nuke => {
            ("Nuke", "Halves the health of everything", Color::srgb(1.0, 0.4, 0.35))
        }
    };
    Style { name: name.into(), effect, color }
}

fn base_boost_style(multiplier: f32) -> Style {
    Style {
        name: format!("Your glucide x{multiplier}").into(),
        effect: "You destroyed a base",
        color: Color::srgb(1.0, 0.6, 0.2),
    }
}

/// the announcement of an event that happens now: a title, a second line, and the colour
pub fn event_announcement(event: &SpecialGameEvent) -> (String, &'static str, Color) {
    let kind = match event {
        SpecialGameEvent::RobberGoblin => SpecialGameEventKind::RobberGoblin,
        SpecialGameEvent::PicoloDeleteCard(_) => SpecialGameEventKind::PicoloDeleteCard,
        SpecialGameEvent::CarbsBoost(_) => SpecialGameEventKind::CarbsBoost,
        SpecialGameEvent::Nuke => SpecialGameEventKind::Nuke,
    };
    let Style { name, effect, color } = style(kind);
    let title = match event {
        SpecialGameEvent::PicoloDeleteCard(1) => format!("{name}: 1 card"),
        SpecialGameEvent::PicoloDeleteCard(count) => format!("{name}: {count} cards"),
        _ => format!("{name}!"),
    };
    (title, effect, color)
}

fn receive_special_events(
    mut messages: MessageReader<FromServer>,
    time: Res<Time<Real>>,
    mut events: ResMut<SpecialEvents>,
) {
    let now = time.elapsed_secs_f64();
    let base_boost =
        |boost: &ProductionBoost| (boost.multiplier, Period::new(now, boost.remaining_secs));
    for FromServer(message) in messages.read() {
        match message {
            ServerMsg::Game(GameEvent::Snapshot { production_boosts, .. }) => {
                events.base_boosts = production_boosts.iter().map(base_boost).collect();
            }
            ServerMsg::Game(GameEvent::ProductionBoostStarted(boost)) => {
                events.base_boosts.push(base_boost(boost));
            }
            ServerMsg::Game(GameEvent::SpecialGameEventIncoming { event, in_secs }) => {
                events.incoming = Some((*event, Period::new(now, *in_secs)));
            }
            ServerMsg::Game(GameEvent::SpecialGameEvent(event)) => {
                events.incoming = None;
                if let SpecialGameEvent::CarbsBoost(seconds) = event {
                    events.boost = Some(Period::new(now, *seconds));
                }
            }
            _ => {}
        }
    }
}

/// holds the cards of the events
#[derive(Component)]
struct EventCards;

/// on a card, which goes away at the end of its `Period`
#[derive(Component)]
struct EventCard;

/// the text with the time left
#[derive(Component)]
struct TimeText;

/// the bar that gets shorter
#[derive(Component)]
struct TimeBar;

/// above the announcements, in their column: they never cover each other
pub fn spawn_special_events(column: &mut ChildSpawnerCommands) {
    column.spawn((
        EventCards,
        Pickable::IGNORE,
        Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), ..default() },
    ));
}

fn spawn_card(
    cards: &mut ChildSpawnerCommands,
    label: &str,
    style: Style,
    period: Period,
    with_effect: bool,
) {
    let card = (
        EventCard,
        period,
        Pickable::IGNORE,
        Node {
            width: CARD_WIDTH,
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
            border: UiRect::left(Val::Px(4.0)),
            border_radius: BorderRadius::all(PANEL_RADIUS),
            ..default()
        },
        BorderColor::all(style.color),
        BackgroundColor(PANEL_COLOR),
    );
    cards.spawn(card).with_children(|card| {
        let header = Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        };
        card.spawn((Pickable::IGNORE, header)).with_children(|header| {
            let names = Node { flex_direction: FlexDirection::Column, ..default() };
            header.spawn((Pickable::IGNORE, names)).with_children(|names| {
                names.spawn(ui_text(label, 12.0, style.color));
                names.spawn(ui_text(style.name, 20.0, Color::WHITE));
            });
            header.spawn((TimeText, period, ui_text("", 28.0, Color::WHITE)));
        });
        if with_effect {
            card.spawn(ui_text(style.effect, 13.0, GREY));
        }
        let track = Node { height: Val::Px(4.0), ..default() };
        card.spawn((Pickable::IGNORE, track, BackgroundColor(TRACK_COLOR))).with_child((
            TimeBar,
            period,
            Pickable::IGNORE,
            Node { width: Val::Percent(100.0), ..default() },
            BackgroundColor(style.color),
        ));
    });
}

fn show_cards(
    mut commands: Commands,
    events: Res<SpecialEvents>,
    list: Single<Entity, With<EventCards>>,
) {
    if !events.is_changed() {
        return;
    }
    commands.entity(*list).despawn_children().with_children(|cards| {
        if let Some((kind, period)) = events.incoming {
            spawn_card(cards, "INCOMING EVENT", style(kind), period, true);
        }
        if let Some(period) = events.boost {
            spawn_card(cards, "ACTIVE EVENT", style(SpecialGameEventKind::CarbsBoost), period, false);
        }
        for (multiplier, period) in &events.base_boosts {
            spawn_card(cards, "BASE DESTROYED", base_boost_style(*multiplier), *period, false);
        }
    });
}

fn update_cards(
    mut commands: Commands,
    time: Res<Time<Real>>,
    cards: Query<(Entity, &Period), With<EventCard>>,
    mut texts: Query<(&Period, &mut Text), With<TimeText>>,
    mut bars: Query<(&Period, &mut Node), With<TimeBar>>,
) {
    let now = time.elapsed_secs_f64();
    for (card, period) in &cards {
        if period.left(now) == 0.0 {
            commands.entity(card).despawn();
        }
    }
    for (period, mut text) in &mut texts {
        let left = clock(period.left(now).ceil() as u64);
        if text.0 != left {
            text.0 = left;
        }
    }
    for (period, mut bar) in &mut bars {
        bar.width = Val::Percent((100.0 * period.left(now) / period.duration) as f32);
    }
}

/// the events of a match do not go on in the next one
fn forget_special_events(mut events: ResMut<SpecialEvents>) {
    *events = SpecialEvents::default();
}

pub struct SpecialEventsPlugin;

impl Plugin for SpecialEventsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpecialEvents>()
            .add_systems(OnExit(AppState::InGame), forget_special_events)
            .add_systems(
                Update,
                (
                    receive_special_events.in_set(FrameSet::Receive),
                    (show_cards, update_cards).chain().in_set(FrameSet::Show),
                ),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_left_stops_at_zero() {
        let period = Period::new(10.0, 30u8);
        assert_eq!(period.left(10.0), 30.0);
        assert_eq!(period.left(25.0), 15.0);
        assert_eq!(period.left(41.0), 0.0);
    }

    #[test]
    fn the_announcement_says_how_many_cards_are_replaced() {
        let title = |count| event_announcement(&SpecialGameEvent::PicoloDeleteCard(count)).0;
        assert_eq!(title(1), "Picolo: 1 card");
        assert_eq!(title(2), "Picolo: 2 cards");
    }
}
