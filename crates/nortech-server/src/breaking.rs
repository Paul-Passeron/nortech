#[cfg(test)]
use std::time::Duration;
use std::time::Instant;

use nortech_core::{
    BlockId, BlockPos,
    breaking::drop_info,
    items::ItemType,
    player::PlayerId,
    registry::{items::ItemRegistry, tool_kinds::ToolKindId},
};

use crate::Server;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Breaking {
    pos: BlockPos,
    instant: Instant,
    tool: Option<ToolKindId>,
    item: Option<ItemType>,
}

impl Breaking {
    pub fn new(
        pos: BlockPos,
        item: Option<ItemType>,
        registry: &ItemRegistry,
    ) -> Self {
        let tool = item
            .as_ref()
            .and_then(|item| registry.get_from_id(item.id)?.tool_kind);
        Self { pos, instant: Instant::now(), item, tool }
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

    pub fn should_drop(&self, breaking: &Breaking, pos: BlockPos) -> bool {
        if breaking.pos != pos {
            return false;
        }
        let drop_info = drop_info(
            self.get_block_or_air(pos),
            breaking.item.as_ref().map(|h| h.id),
            &self.registries.items,
            &self.registries.blocks,
            &self.registries.tiers,
        );
        drop_info.drops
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
        let drop_info = drop_info(
            self.get_block_or_air(pos),
            breaking.item.as_ref().map(|h| h.id),
            &self.registries.items,
            &self.registries.blocks,
            &self.registries.tiers,
        );

        elapsed.as_secs_f32() >= hardness / drop_info.speed - TOLERANCE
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

    pub fn held_tool(&self, player: PlayerId) -> Option<ToolKindId> {
        let id = self.held_item(player)?.id;
        self.registries.items.def(id).tool_kind
    }

    pub fn held_item(&self, player: PlayerId) -> Option<&ItemType> {
        let state = self.player_state(player);
        state
            .inventory
            .get(state.selected_slot)
            .and_then(|stack| Some(stack.item_type()))
    }

    pub fn reset_breaking_on_tool_change(&mut self, player: PlayerId) {
        let tool = self.held_tool(player);
        let held = self.held_item(player).cloned();
        let Some(state) = self.players.get_mut(&player) else { return };
        let Some(b) = &mut state.breaking else { return };
        let matches = match (b.tool, tool) {
            (Some(ta), Some(tb)) if ta == tb => {
                // Ensure they are the exact same tool
                held == b.item
            }
            (Some(_), Some(_)) | (None, Some(_)) | (Some(_), None) => false,
            (None, None) => true,
        };

        if !matches {
            *b = Breaking::new(b.pos, held, &self.registries.items);
        }
    }

    pub fn reset_breakings_on_tool_change(&mut self) {
        let players: Vec<_> = self.players.keys().copied().collect();
        for player in players {
            self.reset_breaking_on_tool_change(player);
        }
    }

    pub fn remove_breakings_at(&mut self, pos: BlockPos) {
        for (_player, state) in self.players.iter_mut() {
            state.breaking.take_if(|b| b.pos == pos);
        }
    }
}
