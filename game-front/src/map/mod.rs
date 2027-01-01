pub mod current;
pub mod draw;
pub mod fog;
mod landing;
pub mod marks;
pub mod models;
mod playable;
mod random;
pub mod resource_owners;
pub mod spell_area;
mod variants;
mod water;

use bevy::prelude::*;

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            current::CurrentMapPlugin,
            draw::DrawPlugin,
            fog::FogPlugin,
            landing::LandingPlugin,
            playable::PlayablePlugin,
            resource_owners::ResourceOwnersPlugin,
            spell_area::SpellAreaPlugin,
        ));
    }
}
