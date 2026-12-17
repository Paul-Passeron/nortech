use nortech_core::{
    registrar::{Regs, check_world_gen_config},
    world_gen::WorldGenConfig,
};
use serde::Deserialize;

use super::*;

fn check_config<C: WorldGenConfig + for<'de> Deserialize<'de>>(file: &str) {
    let mut r = Registrar::new();
    Nortech.register(&mut r);
    let Regs { registries, .. } = r.link().unwrap();

    let path = format!(
        "{}/assets/registries/world_gen/{file}",
        env!("CARGO_MANIFEST_DIR")
    );
    let config: C = read_world_gen_config("nortech", path).unwrap();
    check_world_gen_config(&config, &registries.blocks).unwrap();
}

#[test]
fn noise_config_only_names_registered_blocks() {
    check_config::<noise_gen::Config>("noise.ron");
}

#[test]
fn superflat_config_only_names_registered_blocks() {
    check_config::<superflat::Config>("superflat.ron");
}
