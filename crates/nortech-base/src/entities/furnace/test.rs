use std::num::NonZeroU32;

use nortech_core::{
    BlockPos, World,
    registry::{
        Registry,
        blocks::BlockRegistry,
        items::{ItemDef, ItemId, ItemRegistry},
        recipes::RecipeRegistry,
        tiers::TierRegistry,
    },
};

use super::*;

const ORE_TIME: u16 = 5;
const FURNACE_TIME: u16 = 20;

fn n(count: u32) -> NonZeroU32 {
    NonZeroU32::new(count).unwrap()
}

fn registries() -> Registries {
    let mut items = ItemRegistry::new();
    for name in ["iron_ore", "iron_ingot", "furnace", "dirt"] {
        items.insert(ItemDef::default_item_def(name, "")).ok().unwrap();
    }
    items
        .insert(ItemDef {
            fuel: Some(16000.try_into().unwrap()),
            ..ItemDef::default_item_def("coal", "")
        })
        .ok()
        .unwrap();

    items
        .insert(ItemDef {
            fuel: Some(10.try_into().unwrap()),
            ..ItemDef::default_item_def("small_coal", "")
        })
        .ok()
        .unwrap();

    let id = |name| items.get_id(name).unwrap();

    let mut recipes = RecipeRegistry::new();
    for recipe in [
        SmeltingRecipe {
            name: "ingot".into(),
            input: (id("iron_ore"), n(1)),
            output: (id("iron_ingot"), n(1)),
            processing_time: ORE_TIME,
        },
        SmeltingRecipe {
            name: "furnace".into(),
            input: (id("iron_ingot"), n(10)),
            output: (id("furnace"), n(1)),
            processing_time: FURNACE_TIME,
        },
    ] {
        recipes.insert(Recipe::Smelting(recipe)).ok().unwrap();
    }

    Registries {
        blocks: BlockRegistry::with_air(),
        items,
        recipes,
        tool_kinds: Registry::new(),
        tiers: TierRegistry::new(),
    }
}

fn stack(registries: &Registries, name: &str, count: u32) -> ItemStack {
    ItemStack {
        item: ItemType {
            id: registries.items.get_id(name).unwrap(),
            metadata: ItemMetadata { stack_size_override: None },
        },
        count: n(count),
    }
}

fn put(
    furnace: &mut FurnaceEntity,
    registries: &Registries,
    slot: FurnaceSlot,
    stack: ItemStack,
) {
    let _ = furnace.inventory.extract(slot.index(), u32::MAX);
    let res = furnace.inventory.insert(&registries.items, slot.index(), stack);
    assert!(res.unwrap().leftover.is_none());
}

fn tick(furnace: &mut FurnaceEntity, registries: &Registries, times: u16) {
    let world = World::empty();
    let mut cmds = Vec::new();
    for _ in 0..times {
        furnace.tick(&mut BlockCtx::new(
            BlockPos::new(0, 0, 0),
            &world,
            registries,
            &mut cmds,
        ));
    }
}

fn contents(
    furnace: &FurnaceEntity,
    slot: FurnaceSlot,
) -> Option<(ItemId, u32)> {
    furnace.get_stack(slot).map(|s| (s.id(), s.count().get()))
}

#[test]
fn smelts_ore_into_ingot_in_processing_time_ticks() {
    let r = registries();
    let mut furnace = FurnaceEntity::default();
    put(&mut furnace, &r, FurnaceSlot::Input, stack(&r, "iron_ore", 2));
    put(&mut furnace, &r, FurnaceSlot::Fuel, stack(&r, "coal", 2));

    tick(&mut furnace, &r, ORE_TIME - 1);
    assert_eq!(contents(&furnace, FurnaceSlot::Output), None);

    tick(&mut furnace, &r, 1);
    let ingot = r.items.get_id("iron_ingot").unwrap();
    assert_eq!(contents(&furnace, FurnaceSlot::Output), Some((ingot, 1)));

    tick(&mut furnace, &r, ORE_TIME);
    assert_eq!(contents(&furnace, FurnaceSlot::Output), Some((ingot, 2)));
    assert_eq!(contents(&furnace, FurnaceSlot::Input), None);
}

#[test]
fn does_nothing_with_input_that_matches_no_recipe() {
    let r = registries();
    let mut furnace = FurnaceEntity::default();
    put(&mut furnace, &r, FurnaceSlot::Input, stack(&r, "dirt", 3));

    tick(&mut furnace, &r, 100);

    let dirt = r.items.get_id("dirt").unwrap();
    assert_eq!(contents(&furnace, FurnaceSlot::Input), Some((dirt, 3)));
    assert_eq!(contents(&furnace, FurnaceSlot::Output), None);
}

#[test]
fn blocked_output_keeps_the_result_instead_of_destroying_it() {
    let r = registries();
    let mut furnace = FurnaceEntity::default();
    put(&mut furnace, &r, FurnaceSlot::Input, stack(&r, "iron_ore", 3));
    put(&mut furnace, &r, FurnaceSlot::Fuel, stack(&r, "coal", 1));
    put(&mut furnace, &r, FurnaceSlot::Output, stack(&r, "dirt", 1));

    tick(&mut furnace, &r, ORE_TIME * 10);

    // Only the first ore was consumed, the furnace is waiting.
    let ore = r.items.get_id("iron_ore").unwrap();
    assert_eq!(contents(&furnace, FurnaceSlot::Input), Some((ore, 2)));

    // Free the output: the held ingot comes out right away.
    let _ = furnace.inventory.extract(FurnaceSlot::Output.index(), 1);
    tick(&mut furnace, &r, 1);
    let ingot = r.items.get_id("iron_ingot").unwrap();
    assert_eq!(contents(&furnace, FurnaceSlot::Output), Some((ingot, 1)));
}

#[test]
fn changing_input_mid_smelt_does_not_change_the_recipe() {
    let r = registries();
    let mut furnace = FurnaceEntity::default();
    put(&mut furnace, &r, FurnaceSlot::Input, stack(&r, "iron_ore", 1));
    put(&mut furnace, &r, FurnaceSlot::Fuel, stack(&r, "coal", 32));
    tick(&mut furnace, &r, 2);

    // Would match the furnace recipe if it were allowed to switch.
    put(&mut furnace, &r, FurnaceSlot::Input, stack(&r, "iron_ingot", 10));
    tick(&mut furnace, &r, ORE_TIME - 2);

    let ingot = r.items.get_id("iron_ingot").unwrap();
    assert_eq!(contents(&furnace, FurnaceSlot::Output), Some((ingot, 1)));
    assert_eq!(contents(&furnace, FurnaceSlot::Input), Some((ingot, 10)));
}

#[test]
fn non_matching_item_put_in_mid_smelt_is_not_smelted() {
    let r = registries();
    let mut furnace = FurnaceEntity::default();
    put(&mut furnace, &r, FurnaceSlot::Input, stack(&r, "iron_ore", 1));
    put(&mut furnace, &r, FurnaceSlot::Fuel, stack(&r, "coal", 1));
    tick(&mut furnace, &r, 2);

    put(&mut furnace, &r, FurnaceSlot::Input, stack(&r, "dirt", 5));
    tick(&mut furnace, &r, 100);

    let ingot = r.items.get_id("iron_ingot").unwrap();
    let dirt = r.items.get_id("dirt").unwrap();
    assert_eq!(contents(&furnace, FurnaceSlot::Output), Some((ingot, 1)));
    assert_eq!(contents(&furnace, FurnaceSlot::Input), Some((dirt, 5)));
}

#[test]
fn not_enough_input_does_not_start() {
    let r = registries();
    let mut furnace = FurnaceEntity::default();
    put(&mut furnace, &r, FurnaceSlot::Input, stack(&r, "iron_ingot", 9));

    tick(&mut furnace, &r, FURNACE_TIME * 2);

    let ingot = r.items.get_id("iron_ingot").unwrap();
    assert_eq!(contents(&furnace, FurnaceSlot::Input), Some((ingot, 9)));
    assert_eq!(contents(&furnace, FurnaceSlot::Output), None);
}
