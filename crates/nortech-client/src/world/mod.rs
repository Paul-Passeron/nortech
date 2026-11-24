use bevy::prelude as b;

use nortech_core::{BlockPos, World};

#[cfg(test)]
pub mod test;

#[derive(b::Resource)]
pub struct WorldRes {
    pub world: World,
    last_update: Option<(BlockPos, usize)>,
}

impl WorldRes {
    pub fn new() -> Self {
        Self {
            world: World::empty(),
            last_update: None,
        }
    }
}

impl Default for WorldRes {
    fn default() -> Self {
        Self::new()
    }
}

impl WorldRes {}
