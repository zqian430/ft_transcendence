//! Buffs active on a unit or building: one small line per spell, with the seconds left.

use bevy::prelude::*;
use game_protocol::BuffState;

use crate::game_state::FrameSet;

/// the buffs of a deployed unit or building; `seconds_left` is counted down here
#[derive(Component)]
pub struct Buffs(pub Vec<BuffState>);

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

pub struct BuffsPlugin;

impl Plugin for BuffsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, count_down.in_set(FrameSet::Show));
    }
}
