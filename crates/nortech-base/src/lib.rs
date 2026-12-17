use std::path::PathBuf;

use nortech_core::{
    mods::Mod,
    registrar::{Registrar, read_world_gen_config},
};

use crate::{
    crafting_table::CraftingTable,
    furnace::Furnace,
    greeter::Greeter,
    world_gen::{
        noise_gen::{self, NoiseGen},
        superflat::{self, Superflat},
    },
};

pub mod crafting_table;
pub mod furnace;
pub mod greeter;
pub mod world_gen;

#[cfg(test)]
mod test;

pub struct Nortech;

impl Mod for Nortech {
    fn namespace(&self) -> &'static str {
        "nortech"
    }

    fn register(&self, r: &mut Registrar) {
        let namespace = self.namespace();
        let data_dir = PathBuf::from(format!(
            "{}/assets/registries",
            env!("CARGO_MANIFEST_DIR")
        ));
        r.add_data_dir(namespace, &data_dir).unwrap();
        r.register_entity("nortech", "greeter", Greeter).unwrap();
        r.register_entity("nortech", "furnace", Furnace).unwrap();
        r.register_entity("nortech", "crafting_table", CraftingTable).unwrap();

        let noise: noise_gen::Config = read_world_gen_config(
            "nortech",
            data_dir.join("world_gen/noise.ron"),
        )
        .unwrap();
        r.register_world_gen("nortech", "noise", move |seed, _| {
            NoiseGen::new(seed, noise.clone())
        })
        .unwrap();

        let superflat: superflat::Config = read_world_gen_config(
            "nortech",
            data_dir.join("world_gen/superflat.ron"),
        )
        .unwrap();
        r.register_world_gen("nortech", "superflat", move |_, _| {
            Superflat::new(superflat.clone())
        })
        .unwrap();
    }
}
