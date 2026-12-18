use std::{collections::HashMap, num::NonZeroU32};

use nortech_core::{
    BlockPos, World,
    items::{ItemMetadata, ItemType},
    registry::{
        Registry,
        blocks::BlockRegistry,
        items::{ItemDef, ItemId, ItemRegistry},
        recipes::{Recipe, shaped::ShapedRecipe, shapeless::ShapelessRecipe},
        tiers::TierRegistry,
    },
};

use super::*;

fn n(count: u32) -> NonZeroU32 {
    NonZeroU32::new(count).unwrap()
}

fn registries() -> Registries {
    let mut items = ItemRegistry::new();
    for name in ["stone", "furnace", "plank", "stick", "coal", "small_coal"] {
        items.insert(ItemDef::default_item_def(name, "")).ok().unwrap();
    }
    let id = |name| items.get_id(name).unwrap();
    let (stone, plank) = (Some(id("stone")), Some(id("plank")));

    let mut recipes = RecipeRegistry::new();
    for recipe in [
        Recipe::Shaped(ShapedRecipe {
            name: "furnace".into(),
            pattern: [
                [stone, stone, stone],
                [stone, None, stone],
                [stone, stone, stone],
            ],
            result: (id("furnace"), n(1)),
        }),
        Recipe::Shaped(ShapedRecipe {
            name: "sticks".into(),
            pattern: [[plank, None, None], [plank, None, None], [None; 3]],
            result: (id("stick"), n(4)),
        }),
        Recipe::Shapeless(ShapelessRecipe {
            name: "coal".into(),
            ingredients: HashMap::from([(id("small_coal"), 2)]),
            result: (id("coal"), n(1)),
        }),
    ] {
        recipes.insert(recipe).ok().unwrap();
    }

    Registries {
        blocks: BlockRegistry::with_air(),
        items,
        recipes,
        tool_kinds: Registry::new(),
        tiers: TierRegistry::new(),
    }
}

fn id(r: &Registries, name: &str) -> ItemId {
    r.items.get_id(name).unwrap()
}

fn stack(r: &Registries, name: &str, count: u32) -> ItemStack {
    ItemStack {
        item: ItemType { id: id(r, name), metadata: ItemMetadata::default() },
        count: n(count),
    }
}

fn put(
    table: &mut CraftingTableEntity,
    r: &Registries,
    slot: usize,
    s: ItemStack,
) {
    let res = table.inventory.insert(&r.items, slot, s);
    assert!(res.unwrap().leftover.is_none());
}

fn take(
    table: &mut CraftingTableEntity,
    r: &Registries,
    held: &mut Option<ItemStack>,
) {
    let world = World::empty();
    let mut cmds = Vec::new();
    table.on_menu_click(
        &mut BlockCtx::new(BlockPos::new(0, 0, 0), &world, r, &mut cmds),
        OUTPUT_INDEX as u16,
        ClickButton::Primary,
        held,
    );
}

fn preview(
    table: &CraftingTableEntity,
    r: &Registries,
) -> Option<(ItemId, u32)> {
    table.preview(&r.recipes).map(|s| (s.id(), s.count().get()))
}

fn contents(table: &CraftingTableEntity, slot: usize) -> Option<u32> {
    table.inventory.get(slot).map(|s| s.count().get())
}

fn sticks_at(r: &Registries, top: usize, count: u32) -> CraftingTableEntity {
    let mut table = CraftingTableEntity::default();
    put(&mut table, r, top, stack(r, "plank", count));
    put(&mut table, r, top + GRID_WIDTH, stack(r, "plank", count));
    table
}

#[test]
fn empty_grid_previews_nothing() {
    let r = registries();
    assert_eq!(preview(&CraftingTableEntity::default(), &r), None);
}

#[test]
fn full_pattern_previews_its_result() {
    let r = registries();
    let mut table = CraftingTableEntity::default();
    for slot in (0..GRID_SIZE).filter(|&s| s != 4) {
        put(&mut table, &r, slot, stack(&r, "stone", 1));
    }
    assert_eq!(preview(&table, &r), Some((id(&r, "furnace"), 1)));

    put(&mut table, &r, 4, stack(&r, "stone", 1));
    assert_eq!(preview(&table, &r), None);
}

#[test]
fn small_pattern_matches_anywhere_in_the_grid() {
    let r = registries();
    for top in [0, 1, 2, 3, 4, 5] {
        let table = sticks_at(&r, top, 1);
        assert_eq!(preview(&table, &r), Some((id(&r, "stick"), 4)), "{top}");
    }
}

#[test]
fn extra_item_breaks_a_shaped_match() {
    let r = registries();
    let mut table = sticks_at(&r, 0, 1);
    put(&mut table, &r, 8, stack(&r, "stone", 1));
    assert_eq!(preview(&table, &r), None);
}

#[test]
fn shapeless_needs_the_exact_ingredient_counts() {
    let r = registries();
    let mut table = CraftingTableEntity::default();
    put(&mut table, &r, 2, stack(&r, "small_coal", 5));
    assert_eq!(preview(&table, &r), None);

    put(&mut table, &r, 6, stack(&r, "small_coal", 5));
    assert_eq!(preview(&table, &r), Some((id(&r, "coal"), 1)));

    put(&mut table, &r, 7, stack(&r, "small_coal", 5));
    assert_eq!(preview(&table, &r), None);
}

#[test]
fn taking_the_output_consumes_one_item_per_slot() {
    let r = registries();
    let mut table = sticks_at(&r, 0, 3);
    let mut held = None;

    take(&mut table, &r, &mut held);

    assert_eq!(held, Some(stack(&r, "stick", 4)));
    assert_eq!(contents(&table, 0), Some(2));
    assert_eq!(contents(&table, 3), Some(2));
    assert_eq!(preview(&table, &r), Some((id(&r, "stick"), 4)));
}

#[test]
fn taking_the_last_craft_empties_the_grid() {
    let r = registries();
    let mut table = sticks_at(&r, 0, 1);
    let mut held = None;

    take(&mut table, &r, &mut held);

    assert_eq!(held, Some(stack(&r, "stick", 4)));
    assert_eq!(contents(&table, 0), None);
    assert_eq!(contents(&table, 3), None);
    assert_eq!(preview(&table, &r), None);
}

#[test]
fn taking_adds_to_a_held_stack_of_the_same_item() {
    let r = registries();
    let mut table = sticks_at(&r, 0, 2);
    let mut held = Some(stack(&r, "stick", 10));

    take(&mut table, &r, &mut held);

    assert_eq!(held, Some(stack(&r, "stick", 14)));
    assert_eq!(contents(&table, 0), Some(1));
}

#[test]
fn taking_does_nothing_when_the_result_does_not_fit() {
    let r = registries();
    let max = Inventory::get_stack_size(&r.items, &stack(&r, "stick", 1).item);

    for start in [stack(&r, "stone", 1), stack(&r, "stick", max.get() - 3)] {
        let mut table = sticks_at(&r, 0, 1);
        let mut held = Some(start.clone());

        take(&mut table, &r, &mut held);

        assert_eq!(held, Some(start));
        assert_eq!(contents(&table, 0), Some(1));
        assert_eq!(contents(&table, 3), Some(1));
    }
}

#[test]
fn taking_with_no_recipe_does_nothing() {
    let r = registries();
    let mut table = CraftingTableEntity::default();
    put(&mut table, &r, 0, stack(&r, "stone", 1));
    let mut held = None;

    take(&mut table, &r, &mut held);

    assert_eq!(held, None);
    assert_eq!(contents(&table, 0), Some(1));
}

#[test]
fn grid_survives_save_and_load() {
    let r = registries();
    let table = sticks_at(&r, 4, 7);

    let loaded: CraftingTableEntity =
        bincode::deserialize(&table.save()).unwrap();

    assert_eq!(contents(&loaded, 4), Some(7));
    assert_eq!(contents(&loaded, 7), Some(7));
    assert_eq!(preview(&loaded, &r), Some((id(&r, "stick"), 4)));
}
