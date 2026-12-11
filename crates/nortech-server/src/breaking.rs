#[cfg(test)]
use std::time::Duration;
use std::time::Instant;

use nortech_core::{BlockId, BlockPos};

use crate::Server;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Breaking {
    pos: BlockPos,
    instant: Instant,
}

impl Breaking {
    pub fn new(pos: BlockPos) -> Self {
        Self { pos, instant: Instant::now() }
    }
}

#[cfg(test)]
impl Breaking {
    /// Pretends breaking started `ago` earlier than it did.
    pub fn backdate(&mut self, ago: Duration) {
        self.instant -= ago;
    }
}

impl Server {
    fn hardness(&self, block: BlockId) -> Option<f32> {
        if block == BlockId::AIR {
            return None;
        }
        self.registries.blocks.get_from_id(block)?.hardness
    }

    pub fn hardness_at(&self, pos: BlockPos) -> Option<f32> {
        self.hardness(self.get_block(pos)?)
    }

    pub fn can_break(&self, breaking: &Breaking, pos: BlockPos) -> bool {
        if breaking.pos != pos {
            return false;
        }
        // The block is the same, as its instant should have
        // been reset / removed with each block change
        let Some(hardness) = self.hardness_at(breaking.pos) else {
            return false;
        };
        let elapsed = breaking.instant.elapsed();

        const TOLERANCE: f32 = 0.1;
        elapsed.as_secs_f32() >= hardness - TOLERANCE
    }

    pub fn reset_breakings_at(&mut self, pos: BlockPos) {
        for (_player, state) in self.players.iter_mut() {
            let Some(b) = &mut state.breaking else { continue };
            if b.pos != pos {
                continue;
            }
            b.instant = Instant::now()
        }
    }

    pub fn remove_breakings_at(&mut self, pos: BlockPos) {
        for (_player, state) in self.players.iter_mut() {
            state.breaking.take_if(|b| b.pos == pos);
        }
    }
}
