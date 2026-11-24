use bevy::{
    dev_tools::fps_overlay::FpsOverlayPlugin,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

use nortech_core::player::PlayerId;

use crate::{
    net::NetPlugin,
    player::{
        PlayerPlugin,
        movement::{update_look, update_position},
    },
    render::{chunk::ChunkRenderPlugin, mesh::ChunkMaterial},
    sets::{ClientSet, ClientSetsPlugin},
    world::WorldRes,
};

mod loading;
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
    App::new()
        .insert_resource(WorldRes::default())
        .insert_resource(ClearColor(Color::srgb(0.4, 0.7, 1.0)))
        .add_plugins((
            DefaultPlugins,
            MaterialPlugin::<ChunkMaterial>::default(),
            FpsOverlayPlugin::default(),
            ClientSetsPlugin,
            NetPlugin,
            PlayerPlugin,
            ChunkRenderPlugin,
        ))
        .add_systems(Startup, cursor_grab)
        .add_systems(
            Update,
            (update_look, update_position).in_set(ClientSet::Input),
        )
        .run();
}

fn cursor_grab(mut cursor_options: Single<&mut CursorOptions>) {
    cursor_options.visible = false;
    cursor_options.grab_mode = CursorGrabMode::Locked;
}
