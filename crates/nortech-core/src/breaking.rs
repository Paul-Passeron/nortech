use crate::{
    BlockId,
    registry::{
        blocks::BlockRegistry,
        items::{ItemId, ItemRegistry},
    },
};

pub fn get_breaking_multiplier(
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
