use bevy::prelude as b;

use nortech_core::{ChunkPos, World};

#[cfg(test)]
pub mod test;

#[derive(b::Resource)]
pub struct WorldRes {
    pub world: World,
    pub chunks_to_mesh: Vec<ChunkPos>,
}

impl WorldRes {
    pub fn new() -> Self {
        Self {
            world: World::empty(),
            chunks_to_mesh: Vec::new(),
        }
    }
}

impl Default for WorldRes {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldRes {}
