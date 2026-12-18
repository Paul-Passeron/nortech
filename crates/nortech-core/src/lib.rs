pub use block::*;

pub const TICK_PER_SECOND: u32 = 20;

pub mod aabb;
mod block;
pub mod breaking;
pub mod crafting;
pub mod entities;
pub mod inventory;
pub mod items;
pub mod menu;
pub mod meshing;
pub mod mods;
pub mod player;
pub mod protocol;
pub mod registrar;
pub mod registry;
pub mod streaming;
pub mod textures;
pub mod world_gen;
