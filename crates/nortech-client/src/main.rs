use bevy::{asset::io::AssetSourceBuilder, prelude::*};
use clap::Parser;
use nortech_core::{
    inventory::Inventory, player::PlayerId, registry::Registries,
};

use crate::{
    cli::CliArgs,
    dropped_items::DroppedItemsPlugin,
    fps_overlay::FpsOverlayPlugin,
    logging::{LoggingLevel, LoggingPlugin},
    menus::MenuPlugin,
    net::NetPlugin,
    other_players::OtherPlayersPlugin,
    player::PlayerPlugin,
    registry::RegistryPlugin,
    render::{
        chunk::ChunkRenderPlugin, crosshair::CrosshairPlugin,
        dropped_items::DroppedItemRenderPlugin, hand::HandPlugin,
        item_icon::ItemIconPlugin, item_models::ItemModelsPlugin,
        items::ItemTexturesPlugin, lighting::LightingPlugin,
        players::PlayerRenderPlugin, sky::SkyPlugin,
        textures::BlockTexturesPlugin,
    },
    sets::ClientSetsPlugin,
    ui::UiPlugin,
    world::{
        WorldRes,
        prediction::{edits::PendingEdits, movement::PendingMovements},
    },
};

mod cli;
mod dropped_items;
mod fps_overlay;
mod logging;
mod menus;
mod net;
mod other_players;
mod player;
mod registry;
mod render;
mod sets;
mod ui;
mod world;

#[derive(Event)]
pub struct Welcomed {
    pub player_id: PlayerId,
    pub spawn: Vec3,
    pub registries: Box<Registries>,
    pub inventory: Inventory,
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
    let player_name =
        config.player_name.unwrap_or_else(|| "PaulPPP".to_owned());

    App::new()
        .insert_resource(WorldRes::default())
        .init_resource::<PendingEdits>()
        .init_resource::<PendingMovements>()
        // TODO: move that into mod handling when ready
        .register_asset_source(
            "nortech",
            AssetSourceBuilder::platform_default(
                concat!(env!("CARGO_MANIFEST_DIR"), "/../nortech-base/assets/"),
                None,
            ),
        )
        .add_plugins((
            DefaultPlugins,
            FpsOverlayPlugin::default(),
            ClientSetsPlugin,
            NetPlugin {
                player_name,
                server_addr,
                seed: config.seed,
                world_gen: config.world_gen,
            },
            PlayerPlugin,
            ChunkRenderPlugin,
            CrosshairPlugin,
            (LightingPlugin, SkyPlugin),
            LoggingPlugin { level: logging_level },
            RegistryPlugin,
            BlockTexturesPlugin,
            (ItemTexturesPlugin, ItemIconPlugin, ItemModelsPlugin),
            MenuPlugin,
            UiPlugin,
            (
                (OtherPlayersPlugin, PlayerRenderPlugin),
                (DroppedItemsPlugin, DroppedItemRenderPlugin, HandPlugin),
            ),
        ))
        .run();
}
