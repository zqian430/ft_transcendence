// Removes the "Loading ..." screen of index.html once everything is ready:
// the models are loaded and their shaders are compiled. Before that, the page
// stutters, and the login popup (web-front/src/popup.tsx) waits for this removal.
// Same method as Bevy's example examples/showcase/loading_screen.rs.

use bevy::prelude::*;
use bevy::render::render_resource::PipelineCache;
use bevy::render::{MainWorld, RenderApp};

use crate::camera::persp_cam::CamBackground;

// a shader enters the waiting list only once its model is drawn: everything must
// stay ready this many frames in a row before we trust it
const CONFIRMATION_FRAMES: u32 = 5;

pub struct LoadingScreenPlugin;

impl Plugin for LoadingScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PipelinesReady>()
            .add_systems(Update, remove_loading_screen);
        // the shaders are compiled in the render world, a separate part of Bevy:
        // during ExtractSchedule, it can write into the game's world
        app.sub_app_mut(RenderApp)
            .add_systems(ExtractSchedule, update_pipelines_ready);
    }
}

// true when no shader is waiting to be compiled
#[derive(Resource, Default)]
struct PipelinesReady(bool);

// runs in the render world, each frame
fn update_pipelines_ready(mut main_world: ResMut<MainWorld>, pipelines: Res<PipelineCache>) {
    if let Some(mut ready) = main_world.get_resource_mut::<PipelinesReady>() {
        ready.0 = pipelines.waiting_pipelines().count() == 0;
    }
}

// runs in the game's world, each frame
fn remove_loading_screen(
    asset_server: Res<AssetServer>,
    pipelines_ready: Res<PipelinesReady>,
    models: Query<&WorldAssetRoot, With<CamBackground>>,
    mut ready_frames: Local<u32>,
    mut removed: Local<bool>,
) {
    if *removed {
        return;
    }
    // the model, and everything in it (meshes, textures...), is loaded
    let models_loaded = models
        .iter()
        .all(|model| asset_server.is_loaded_with_dependencies(&model.0));

    if models_loaded && pipelines_ready.0 {
        *ready_frames += 1;
    } else {
        *ready_frames = 0;
    }

    if *ready_frames == CONFIRMATION_FRAMES {
        remove_html_loading_screen();
        *removed = true;
    }
}

fn remove_html_loading_screen() {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(document) = window.document() else {
            return;
        };
        if let Some(loading) = document.get_element_by_id("loading-screen") {
            loading.remove();
        }
    }
}
