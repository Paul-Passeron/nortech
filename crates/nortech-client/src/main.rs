use bevy::{
    dev_tools::fps_overlay::FpsOverlayPlugin,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use clap::Parser;
use nortech_core::{player::PlayerId, registry::Registries};

use crate::{
    cli::CliArgs,
    logging::{LoggingLevel, LoggingPlugin},
    net::NetPlugin,
    player::PlayerPlugin,
    registry::RegistryPlugin,
    render::{
        chunk::ChunkRenderPlugin, crosshair::CrosshairPlugin,
        items::ItemTexturesPlugin, lighting::LightingPlugin,
        textures::BlockTexturesPlugin,
    },
    sets::ClientSetsPlugin,
    world::{WorldRes, prediction::PendingEdits},
};

mod cli;
mod logging;
mod net;
mod player;
mod registry;
mod render;
mod sets;
mod world;

#[derive(Event)]
pub struct Welcomed {
    pub player_id: PlayerId,
    pub spawn: Vec3,
    pub registries: Registries,
}

fn main() {
    let config = CliArgs::parse();

    let logging_level = match config.log_level {
        Some(s) if s == "info" => LoggingLevel::Info,
        Some(s) if s == "warn" => LoggingLevel::Warn,
        Some(s) if s == "error" => LoggingLevel::Error,
        Some(s) => {
            eprintln!("Invalid logging level `{s}`. Aborting...");
            return;
        }
        None => LoggingLevel::default(),
    };

    let server_addr = config.addr;

    App::new()
        .insert_resource(WorldRes::default())
        .init_resource::<PendingEdits>()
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
            RegistryPlugin,
            BlockTexturesPlugin,
            ItemTexturesPlugin,
        ))
        .add_systems(Startup, cursor_grab)
        .run();
}

fn cursor_grab(mut cursor_options: Single<&mut CursorOptions>) {
    cursor_options.visible = false;
    cursor_options.grab_mode = CursorGrabMode::Locked;
}
