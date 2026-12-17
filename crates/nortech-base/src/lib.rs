use std::path::PathBuf;

use nortech_core::{
    entities::{
        crafting_table::CraftingTable, furnace::Furnace, greeter::Greeter,
    },
    mods::Mod,
    registrar::{Registrar, read_world_gen_config},
    world_gen::{
        noise_gen::{self, NoiseGen},
        superflat::{self, Superflat},
    },
};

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
        r.register_entity("nortech", "greeter", Greeter)
            .map_err(|x| vec![x])
            .unwrap();
        r.register_entity("nortech", "furnace", Furnace)
            .map_err(|x| vec![x])
            .unwrap();
        r.register_entity("nortech", "crafting_table", CraftingTable)
            .map_err(|x| vec![x])
            .unwrap();

        let noise: noise_gen::Config = read_world_gen_config(
            "nortech",
            data_dir.join("world_gen/noise.ron"),
        )
        .map_err(|x| vec![x])
        .unwrap();
        let noise_config = noise.clone();
        r.register_world_gen("nortech", "noise", move |seed, _| {
            NoiseGen::new(seed, noise_config.clone())
        })
        .map_err(|x| vec![x])
        .unwrap();

        let superflat: superflat::Config = read_world_gen_config(
            "nortech",
            data_dir.join("world_gen/superflat.ron"),
        )
        .map_err(|x| vec![x])
        .unwrap();
        let superflat_config = superflat.clone();
        r.register_world_gen("nortech", "superflat", move |_, _| {
            Superflat::new(superflat_config.clone())
        })
        .map_err(|x| vec![x])
        .unwrap();
    }
}
