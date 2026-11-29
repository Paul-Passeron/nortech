#![feature(alloc_slice_into_array)]

pub use block::*;

pub const TICK_PER_SECOND: u32 = 20;

pub mod aabb;
mod block;
pub mod meshing;
pub mod player;
pub mod protocol;
pub mod registry;
pub mod streaming;
pub mod textures;
