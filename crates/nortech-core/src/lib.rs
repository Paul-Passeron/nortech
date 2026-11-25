#![feature(alloc_slice_into_array)]

pub use block::*;

pub mod aabb;
mod block;
pub mod meshing;
pub mod player;
pub mod protocol;
