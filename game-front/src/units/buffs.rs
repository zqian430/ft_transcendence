//! Buffs active on a unit or building: one small line per spell, with the seconds left.

use bevy::prelude::*;
use game_protocol::BuffState;

use crate::game_state::FrameSet;
use crate::map::spell_area::color_of;
use crate::ui::shared::ui_text;

const BUFF_FONT: f32 = 10.0;
/// dark text stays readable on every spell colour
const BUFF_TEXT: Color = Color::BLACK;

/// the buffs of a deployed unit or building; `seconds_left` is counted down here
#[derive(Component)]
pub struct Buffs(pub Vec<BuffState>);

/// the column of buff lines inside the label of a unit
#[derive(Component)]
pub struct BuffRows {
    unit: Entity,
    /// (spell, whole seconds left) of the lines on screen
    shown: Vec<(String, u32)>,
}

/// an empty column for the buffs of `unit`
pub fn buff_rows(unit: Entity) -> impl Bundle {
    (
        BuffRows { unit, shown: Vec::new() },
        Pickable::IGNORE,
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(1.0),
            ..default()
        },
    )
}

/// the server only sends the time left now and then: count down in between
fn count_down(time: Res<Time>, mut units: Query<&mut Buffs>) {
    for mut buffs in &mut units {
        // leave the units without buffs unchanged
        if buffs.0.is_empty() {
            continue;
        }
        buffs.0.retain_mut(|buff| {
            buff.seconds_left -= time.delta_secs();
            buff.seconds_left > 0.0
        });
    }
}

/// writes the lines again when a buff or its number of seconds changed
fn show_buffs(
    mut commands: Commands,
    units: Query<&Buffs>,
    mut columns: Query<(Entity, &mut BuffRows)>,
) {
    for (column, mut rows) in &mut columns {
        let Ok(buffs) = units.get(rows.unit) else {
            continue;
        };
        let wanted: Vec<(String, u32)> = buffs
            .0
            .iter()
            .map(|buff| (buff.card.clone(), buff.seconds_left.ceil() as u32))
            .collect();
        if rows.shown == wanted {
            continue;
        }
        commands.entity(column).despawn_children().with_children(|parent| {
            for (card, seconds) in &wanted {
                parent.spawn((
                    ui_text(format!("{card} {seconds}"), BUFF_FONT, BUFF_TEXT),
                    // one line, even when wider than the label
                    TextLayout::no_wrap(),
                    Node { padding: UiRect::horizontal(Val::Px(2.0)), ..default() },
                    BackgroundColor(color_of(card)),
                ));
            }
        });
        rows.shown = wanted;
    }
}

pub struct BuffsPlugin;

impl Plugin for BuffsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (count_down, show_buffs).chain().in_set(FrameSet::Show));
    }
}
