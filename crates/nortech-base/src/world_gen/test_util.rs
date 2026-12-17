use nortech_core::registry::blocks::{BlockDef, BlockRegistry};

/// Air and the blocks the generator tests place.
pub fn registry() -> BlockRegistry {
    let mut blocks = BlockRegistry::with_air();
    for name in [
        "stone", "dirt", "grass", "log", "leaves", "plank", "iron_ore",
        "coal_ore",
    ] {
        let name = format!("nortech:{name}");
        blocks.insert(BlockDef { name, ..BlockDef::air() }).ok().unwrap();
    }
    blocks
}
