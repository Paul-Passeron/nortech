use bevy::prelude as b;
use nortech_core::{ChunkPos, World};

pub mod prediction;
#[cfg(test)]
pub mod test;

#[derive(b::Resource)]
pub struct WorldRes {
    pub world: World,
    /// Chunks whose blocks changed. They and all their loaded neighbours get
    /// remeshed, since an edit on a border can uncover a neighbour's face.
    pub chunks_to_mesh: Vec<ChunkPos>,
    /// Chunks that were just received. They get meshed, but their neighbours
    /// only get remeshed if they already have a mesh: a new chunk can only
    /// hide a neighbour's faces, never add any.
    pub chunks_received: Vec<ChunkPos>,
}

impl WorldRes {
    pub fn new() -> Self {
        Self {
            world: World::empty(),
            chunks_to_mesh: Vec::new(),
            chunks_received: Vec::new(),
        }
    }
}

impl Default for WorldRes {
    fn default() -> Self {
        Self::new()
    }
}
