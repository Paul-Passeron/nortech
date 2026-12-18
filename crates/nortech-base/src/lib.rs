use std::path::PathBuf;

use const_format::concatcp;
use nortech_core::{
    items::{ItemMetadata, ItemStack, ItemType},
    mods::{HookCtx, Mod},
    player::{PlayerId, PlayerPosition},
    registrar::{Registrar, read_world_gen_config},
    registry::items::ItemRegistry,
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

fn item(name: &str, count: u32, registry: &ItemRegistry) -> ItemStack {
    ItemStack {
        item: ItemType {
            id: registry.get_id(name).unwrap(),
            metadata: ItemMetadata::default(),
        },
        count: count.try_into().unwrap(),
    }
}

pub fn starting_inv(registry: &ItemRegistry) -> Vec<ItemStack> {
    vec![
        item("nortech:wood_pickaxe", 1, registry),
        item("nortech:iron_pickaxe", 1, registry),
        item("nortech:stone", 123, registry),
    ]
}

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
        player: PlayerId,
        _name: String,
        _position: PlayerPosition,
        ctx: &mut HookCtx,
    ) {
        ctx.give(player, starting_inv(&ctx.registries.items));
    }
}
