use glam::Vec3;
use nortech_core::{
    BlockId, BlockPos,
    items::{ItemStack, dropped::DroppedItem},
    protocol::BlockChangedMsg,
};

use crate::{Server, Target};

impl Server {
    pub fn apply_place_block_cmd(&mut self, block: BlockId, pos: BlockPos) {
        if self.world.get_block(pos) != Some(BlockId::AIR) {
            return;
        }
        if self.set_block(pos, block, false) {
            self.send(
                Target::HasChunk(pos.chunk()),
                BlockChangedMsg { pos, block },
            );
        }
    }

    pub fn apply_break_block_cmd(&mut self, pos: BlockPos) {
        if self.world.get_block_or_air(pos) == BlockId::AIR {
            return;
        }
        if self.set_block(pos, BlockId::AIR, false) {
            self.send(
                Target::HasChunk(pos.chunk()),
                BlockChangedMsg { pos, block: BlockId::AIR },
            );
        }
    }

    pub fn apply_drop_block_cmd(
        &mut self,
        item: ItemStack,
        pos: Vec3,
        velocity: Vec3,
    ) {
        let id =
            self.world.add_dropped_item(DroppedItem::new(item, pos, velocity));
        self.announce_dropped_item(id);
    }
}
