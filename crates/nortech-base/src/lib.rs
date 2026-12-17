use std::path::PathBuf;

use const_format::concatcp;
use nortech_core::{
    mods::Mod,
    registrar::{Registrar, read_world_gen_config},
};

use crate::{
    entities::{
        crafting_table::CraftingTable, furnace::Furnace, greeter::Greeter,
    },
    world_gen::{
        noise_gen::{self, NoiseGen},
        superflat::{self, Superflat},
    },
};

pub mod entities;
pub mod world_gen;

#[cfg(test)]
mod test;

/// Registry name of the world generator used when none is chosen.
pub const DEFAULT_WORLD_GEN: &str = concatcp!(NAMESPACE, ":noise");

pub const NAMESPACE: &str = "nortech";

const DIR: &str = env!("CARGO_MANIFEST_DIR");

pub struct Nortech;

impl Mod for Nortech {
    fn namespace(&self) -> &'static str {
        NAMESPACE
    }

    fn register(&self, r: &mut Registrar) {
        let namespace = self.namespace();
        let data_dir = PathBuf::from(format!("{DIR}/assets/registries",));
        r.add_data_dir(namespace, &data_dir).unwrap();
        r.register_entity(NAMESPACE, "greeter", Greeter).unwrap();
        r.register_entity(NAMESPACE, "furnace", Furnace).unwrap();
        r.register_entity(NAMESPACE, "crafting_table", CraftingTable).unwrap();

        let noise: noise_gen::Config = read_world_gen_config(
            NAMESPACE,
            data_dir.join("world_gen/noise.ron"),
        )
        .unwrap();
        r.register_world_gen(NAMESPACE, "noise", noise, |seed, config, _| {
            NoiseGen::new(seed, config.clone())
        })
        .unwrap();

        let superflat: superflat::Config = read_world_gen_config(
            NAMESPACE,
            data_dir.join("world_gen/superflat.ron"),
        )
        .unwrap();
        r.register_world_gen(
            NAMESPACE,
            "superflat",
            superflat,
            |_, config, _| Superflat::new(config.clone()),
        )
        .unwrap();
    }

    fn on_player_connected(
        &mut self,
        _player: nortech_core::player::PlayerId,
        name: String,
        _position: nortech_core::player::PlayerPosition,
        _ctx: &mut nortech_core::mods::HookCtx,
    ) {
        // TODO: Give starting inventory to player when dev feature is enabled
        println!("Nortech says hello to {name}")
    }
}
