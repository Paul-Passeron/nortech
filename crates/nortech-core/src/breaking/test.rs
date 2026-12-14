use super::*;
use crate::registry::{
    blocks::BlockDef,
    items::ItemDef,
    tiers::TierDef,
    tool_kinds::{ToolKindDef, ToolKindRegistry},
};

struct Fixture {
    blocks: BlockRegistry,
    items: ItemRegistry,
    tiers: TierRegistry,
}

impl Fixture {
    fn new() -> Self {
        let mut kinds = ToolKindRegistry::new();
        let pickaxe =
            kinds.insert(ToolKindDef { name: "pickaxe".into() }).unwrap();
        let shovel =
            kinds.insert(ToolKindDef { name: "shovel".into() }).unwrap();

        let mut tiers = TierRegistry::new();
        let wood =
            tiers.insert(TierDef { name: "wood".into(), level: 100 }).unwrap();
        let iron =
            tiers.insert(TierDef { name: "iron".into(), level: 200 }).unwrap();

        let block = |name: &str, tool, tier| BlockDef {
            name: name.into(),
            solid: true,
            seethrough: false,
            hardness: Some(1.0),
            tool,
            tier,
            ..BlockDef::air()
        };
        let mut blocks = BlockRegistry::with_air();
        blocks
            .extend([
                block("plank", None, None),
                block("dirt", Some(shovel), None),
                block("stone", Some(pickaxe), Some(wood)),
                block("iron_ore", Some(pickaxe), Some(iron)),
                block("odd", None, Some(iron)),
            ])
            .unwrap();

        let tool = |name: &str, kind, tier, speed| ItemDef {
            tool_kind: kind,
            tier,
            speed_multiplier: speed,
            ..ItemDef::default_item_def(name, "")
        };
        let mut items = ItemRegistry::new();
        items
            .extend([
                ItemDef::default_item_def("stick", ""),
                tool("wood_pickaxe", Some(pickaxe), Some(wood), 2.0),
                tool("iron_pickaxe", Some(pickaxe), Some(iron), 4.0),
                tool("wood_shovel", Some(shovel), Some(wood), 1.5),
                tool("untiered_pickaxe", Some(pickaxe), None, 3.0),
                tool("tiered_stick", None, Some(iron), 1.0),
            ])
            .unwrap();

        Self { blocks, items, tiers }
    }

    fn info(&self, block: &str, tool: Option<&str>) -> DropInfo {
        let block = self.blocks.get_id(block).unwrap();
        let tool = tool.map(|t| self.items.get_id(t).unwrap());
        drop_info(block, tool, &self.items, &self.blocks, &self.tiers)
    }

    fn drops(&self, block: &str, tool: Option<&str>) -> bool {
        self.info(block, tool).drops
    }
}

#[test]
fn block_without_required_tool_drops_with_anything() {
    let f = Fixture::new();
    assert!(f.drops("plank", None));
    assert!(f.drops("plank", Some("stick")));
    assert!(f.drops("plank", Some("iron_pickaxe")));
}

#[test]
fn block_with_tool_but_no_tier_drops_by_hand() {
    let f = Fixture::new();
    assert!(f.drops("dirt", None));
    assert!(f.drops("dirt", Some("wood_pickaxe")));
}

#[test]
fn tiered_block_does_not_drop_by_hand() {
    let f = Fixture::new();
    assert!(!f.drops("stone", None));
    assert!(!f.drops("stone", Some("stick")));
}

#[test]
fn tool_of_exactly_the_block_tier_drops_it() {
    let f = Fixture::new();
    assert!(f.drops("stone", Some("wood_pickaxe")));
    assert!(f.drops("iron_ore", Some("iron_pickaxe")));
}

#[test]
fn higher_tier_tool_drops_lower_tier_block() {
    let f = Fixture::new();
    assert!(f.drops("stone", Some("iron_pickaxe")));
}

#[test]
fn lower_tier_tool_does_not_drop_higher_tier_block() {
    let f = Fixture::new();
    assert!(!f.drops("iron_ore", Some("wood_pickaxe")));
}

#[test]
fn tool_of_the_wrong_kind_does_not_drop_tiered_block() {
    let f = Fixture::new();
    assert!(!f.drops("stone", Some("wood_shovel")));
}

#[test]
fn tool_without_tier_or_kind_counts_as_hand() {
    let f = Fixture::new();
    assert!(!f.drops("stone", Some("untiered_pickaxe")));
    assert!(!f.drops("stone", Some("tiered_stick")));
}

#[test]
fn tier_on_a_block_without_required_tool_is_ignored() {
    let f = Fixture::new();
    assert!(f.drops("odd", None));
}

#[test]
fn unknown_block_drops_nothing() {
    let f = Fixture::new();
    let unknown = BlockId(f.blocks.len() as _);
    let info = drop_info(unknown, None, &f.items, &f.blocks, &f.tiers);
    assert!(!info.drops);
    assert_eq!(info.speed, 1.0);
}

#[test]
fn unknown_tier_counts_as_level_zero() {
    let f = Fixture::new();
    // Same blocks and items, but the tiers they point at are missing.
    let empty = TierRegistry::new();
    let stone = f.blocks.get_id("stone").unwrap();
    let pick = f.items.get_id("iron_pickaxe").unwrap();
    let info = drop_info(stone, Some(pick), &f.items, &f.blocks, &empty);
    assert!(info.drops);
}

#[test]
fn speed_uses_matching_tool_multiplier_regardless_of_tier() {
    let f = Fixture::new();
    assert_eq!(f.info("stone", Some("wood_pickaxe")).speed, 2.0);
    // Too low a tier to drop, but still mines at the tool's speed.
    assert_eq!(f.info("iron_ore", Some("wood_pickaxe")).speed, 2.0);
    assert_eq!(f.info("iron_ore", Some("iron_pickaxe")).speed, 4.0);
}

#[test]
fn speed_is_one_without_a_matching_tool() {
    let f = Fixture::new();
    assert_eq!(f.info("stone", None).speed, 1.0);
    assert_eq!(f.info("stone", Some("wood_shovel")).speed, 1.0);
    assert_eq!(f.info("plank", Some("iron_pickaxe")).speed, 1.0);
}
