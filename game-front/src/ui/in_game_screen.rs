use bevy::prelude::*;

#[derive(Component)]
pub struct InGameUi;

pub fn despawn_in_game_ui(mut commands: Commands, query: Query<Entity, With<InGameUi>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
