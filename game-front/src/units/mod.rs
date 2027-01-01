mod attacks;
mod buffs;
pub mod deployed;
mod hover;
mod labels;
pub mod models;
mod preview;
mod ring;
pub mod select;
pub mod target;

use bevy::prelude::*;

pub struct UnitsPlugin;

impl Plugin for UnitsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            attacks::AttacksPlugin,
            buffs::BuffsPlugin,
            deployed::DeployedPlugin,
            hover::HoverPlugin,
            labels::LabelsPlugin,
            preview::PreviewPlugin,
            select::SelectPlugin,
            target::TargetPlugin,
        ));
    }
}
