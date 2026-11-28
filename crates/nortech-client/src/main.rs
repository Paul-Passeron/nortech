use bevy::{
    dev_tools::fps_overlay::FpsOverlayPlugin,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use nortech_core::player::PlayerId;

use crate::{
    logging::{LoggingLevel, LoggingPlugin},
    net::NetPlugin,
    player::PlayerPlugin,
    render::{
        chunk::ChunkRenderPlugin, crosshair::CrosshairPlugin,
        lighting::LightingPlugin,
    },
    sets::ClientSetsPlugin,
    world::WorldRes,
};

mod loading;
mod logging;
mod net;
mod player;
mod render;
mod sets;
mod world;

#[derive(Event)]
pub struct Welcomed {
    pub player_id: PlayerId,
    pub spawn: Vec3,
}

fn main() {
    let server_addr = std::env::args().nth(1);
    let logging_level = match std::env::args().nth(2) {
        Some(s) if s == "info" => LoggingLevel::Info,
        Some(s) if s == "warn" => LoggingLevel::Warn,
        Some(s) if s == "error" => LoggingLevel::Error,
        Some(s) => {
            eprintln!("Invalid logging level `{s}`. Aborting...");
            return;
        }
        None => LoggingLevel::default(),
    };

    App::new()
        .insert_resource(WorldRes::default())
        .insert_resource(ClearColor(Color::srgb(0.4, 0.7, 1.0)))
        .add_plugins((
            DefaultPlugins,
            FpsOverlayPlugin::default(),
            ClientSetsPlugin,
            NetPlugin { server_addr },
            PlayerPlugin,
            ChunkRenderPlugin,
            CrosshairPlugin,
            LightingPlugin,
            LoggingPlugin { level: logging_level },
        ))
        .add_systems(Startup, cursor_grab)
        .run();
}

fn cursor_grab(mut cursor_options: Single<&mut CursorOptions>) {
    cursor_options.visible = false;
    cursor_options.grab_mode = CursorGrabMode::Locked;
}
