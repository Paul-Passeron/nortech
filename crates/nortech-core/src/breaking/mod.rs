use crate::{
    BlockId,
    registry::{
        blocks::BlockRegistry,
        items::{ItemId, ItemRegistry},
        tiers::{TierId, TierRegistry},
        tool_kinds::ToolKindId,
    },
};

#[cfg(test)]
mod test;

pub struct DropInfo {
    pub speed: f32,
    pub drops: bool,
}

fn get_breaking_multiplier(
    block: BlockId,
    tool: Option<ItemId>,
    items: &ItemRegistry,
    blocks: &BlockRegistry,
) -> f32 {
    get_breaking_multiplier_impl(block, tool, items, blocks).unwrap_or(1.0)
}

fn get_breaking_multiplier_impl(
    block: BlockId,
    tool: Option<ItemId>,
    items: &ItemRegistry,
    blocks: &BlockRegistry,
) -> Option<f32> {
    let expected_tool = blocks.get_from_id(block)?.tool?;
    let tool = tool?;
    let tool_id = items.def(tool).tool_kind?;
    if tool_id != expected_tool {
        return None;
    }
    Some(items.def(tool).speed_multiplier)
}

fn get_tier_level(tier: TierId, tiers: &TierRegistry) -> u32 {
    let Some(expected_tier_def) = tiers.get_from_id(tier) else {
        return 0;
    };
    expected_tier_def.level
}

fn get_block_drop_level(
    block: BlockId,
    blocks: &BlockRegistry,
    tiers: &TierRegistry,
) -> u32 {
    let Some(def) = blocks.get_from_id(block) else { return 0 };
    let Some(expected_tier) = def.tier else { return 0 };
    get_tier_level(expected_tier, tiers)
}

fn get_tool_level(
    tool: Option<ItemId>,
    expected_kind: ToolKindId,
    items: &ItemRegistry,
    tiers: &TierRegistry,
) -> u32 {
    let Some(tool) = tool else { return 0 };
    let def = items.def(tool);
    let Some(current_tier) = def.tier else { return 0 };
    let Some(current_tool) = def.tool_kind else { return 0 };
    if current_tool != expected_kind {
        return 0;
    }
    get_tier_level(current_tier, tiers)
}

fn drops(
    block: BlockId,
    tool: Option<ItemId>,
    items: &ItemRegistry,
    blocks: &BlockRegistry,
    tiers: &TierRegistry,
) -> bool {
    let Some(block_def) = blocks.get_from_id(block) else { return false };
    let Some(expected_tool) = block_def.tool else { return true };
    let current_tool_level = get_tool_level(tool, expected_tool, items, tiers);
    let block_level = get_block_drop_level(block, blocks, tiers);
    block_level <= current_tool_level
}

pub fn drop_info(
    block: BlockId,
    tool: Option<ItemId>,
    items: &ItemRegistry,
    blocks: &BlockRegistry,
    tiers: &TierRegistry,
) -> DropInfo {
    let speed = get_breaking_multiplier(block, tool, items, blocks);
    let drops = drops(block, tool, items, blocks, tiers);
    DropInfo { speed, drops }
}
