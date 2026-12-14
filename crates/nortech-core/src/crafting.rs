//! WARNING
//! This assumes that the crafting inventory is laid out in a specific way:
//! - `0..n-1` are input slots
//! - `n` is the output slot

use crate::{
    inventory::Inventory,
    items::{ItemMetadata, ItemStack, ItemType},
    menu::ClickButton,
    registry::{
        Registries,
        recipes::{CraftingGrid, Recipe, RecipeRegistry},
    },
};

pub fn grid(
    inventory: &Inventory,
    width: usize,
    height: usize,
) -> CraftingGrid {
    std::array::from_fn(|row| {
        std::array::from_fn(|col| {
            if row >= height || col >= width {
                return None;
            }
            inventory.get(row * width + col).map(ItemStack::id)
        })
    })
}

pub fn preview(
    inventory: &Inventory,
    width: usize,
    height: usize,
    recipes: &RecipeRegistry,
) -> Option<ItemStack> {
    let grid = grid(inventory, width, height);
    let shaped = || {
        recipes.iter().find_map(|(_, recipe)| match recipe {
            Recipe::Shaped(r) if r.matches(&grid) => Some(r.result),
            _ => None,
        })
    };
    let shapeless = || {
        recipes.iter().find_map(|(_, recipe)| match recipe {
            Recipe::Shapeless(r) if r.matches(&grid) => Some(r.result),
            _ => None,
        })
    };
    let (id, count) = shaped().or_else(shapeless)?;
    Some(ItemStack {
        item: ItemType { id, metadata: ItemMetadata::default() },
        count,
    })
}

pub fn take_output(
    inventory: &mut Inventory,
    width: usize,
    height: usize,
    registries: &Registries,
    held: &mut Option<ItemStack>,
) {
    let Some(result) = preview(inventory, width, height, &registries.recipes)
    else {
        return;
    };
    let new_held = match held {
        None => result,
        Some(h) if h.item == result.item => {
            let Some(count) = h.count.checked_add(result.count.get()) else {
                return;
            };
            if count > Inventory::get_stack_size(&registries.items, &h.item) {
                return;
            }
            ItemStack { item: h.item.clone(), count }
        }
        Some(_) => return,
    };

    for slot in 0..(width * height) {
        let _ = inventory.extract(slot, 1);
    }
    *held = Some(new_held);
}

pub fn on_menu_click(
    inventory: &mut Inventory,
    width: usize,
    height: usize,
    registries: &Registries,
    slot: u16,
    button: ClickButton,
    held: &mut Option<ItemStack>,
) {
    let slot = slot as usize;
    let size = width * height;
    if slot < size {
        if let Ok(res) =
            inventory.click_slot(slot, button, held.clone(), &registries.items)
        {
            *held = res.held;
        }
    } else if slot == size {
        take_output(inventory, width, height, registries, held);
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, num::NonZeroU32};

    use super::*;
    use crate::registry::{
        blocks::BlockRegistry,
        items::{ItemDef, ItemRegistry},
        recipes::{shaped::ShapedRecipe, shapeless::ShapelessRecipe},
        tiers::TierRegistry,
        tool_kinds::ToolKindRegistry,
    };

    const WIDTH: usize = 2;
    const HEIGHT: usize = 2;

    fn n(count: u32) -> NonZeroU32 {
        NonZeroU32::new(count).unwrap()
    }

    fn registries() -> Registries {
        let mut items = ItemRegistry::new();
        for name in ["ore", "coal", "plank", "stick"] {
            items.insert(ItemDef::default_item_def(name, "")).ok().unwrap();
        }
        let id = |name| items.get_id(name).unwrap();
        let plank = Some(id("plank"));

        let mut recipes = RecipeRegistry::new();
        for recipe in [
            Recipe::Shapeless(ShapelessRecipe {
                name: "coal".into(),
                ingredients: HashMap::from([(id("ore"), 2)]),
                result: (id("coal"), n(3)),
            }),
            Recipe::Shaped(ShapedRecipe {
                name: "sticks".into(),
                pattern: [[plank, None, None], [plank, None, None], [None; 3]],
                result: (id("stick"), n(4)),
            }),
        ] {
            recipes.insert(recipe).ok().unwrap();
        }

        Registries {
            blocks: BlockRegistry::with_air(),
            items,
            recipes,
            tool_kinds: ToolKindRegistry::new(),
            tiers: TierRegistry::new(),
        }
    }

    fn inventory_with(r: &Registries, items: &[(usize, &str)]) -> Inventory {
        let mut inventory = Inventory::new(WIDTH * HEIGHT + 1);
        for &(slot, name) in items {
            let stack = ItemStack {
                item: ItemType {
                    id: r.items.get_id(name).unwrap(),
                    metadata: ItemMetadata::default(),
                },
                count: n(1),
            };
            inventory.insert(&r.items, slot, stack).unwrap();
        }
        inventory
    }

    fn preview_name(r: &Registries, inventory: &Inventory) -> Option<String> {
        preview(inventory, WIDTH, HEIGHT, &r.recipes)
            .map(|s| r.items.get_from_id(s.id()).unwrap().name.clone())
    }

    #[test]
    fn small_grid_reads_each_slot_once() {
        let r = registries();
        let ore = Some(r.items.get_id("ore").unwrap());
        let inventory = inventory_with(
            &r,
            &[(0, "ore"), (1, "ore"), (2, "ore"), (3, "ore")],
        );
        assert_eq!(
            grid(&inventory, WIDTH, HEIGHT),
            [[ore, ore, None], [ore, ore, None], [None; 3]],
        );
    }

    #[test]
    fn single_item_in_bottom_left_does_not_count_twice() {
        let r = registries();
        let inventory = inventory_with(&r, &[(2, "ore")]);
        assert_eq!(preview_name(&r, &inventory), None);
    }

    #[test]
    fn shapeless_matches_in_any_slots_of_small_grid() {
        let r = registries();
        for slots in [[0, 1], [2, 3], [0, 2], [1, 3], [0, 3], [1, 2]] {
            let inventory =
                inventory_with(&r, &[(slots[0], "ore"), (slots[1], "ore")]);
            assert_eq!(
                preview_name(&r, &inventory).as_deref(),
                Some("coal"),
                "{slots:?}"
            );
        }
    }

    #[test]
    fn shaped_matches_in_small_grid() {
        let r = registries();
        for slots in [[0, 2], [1, 3]] {
            let inventory =
                inventory_with(&r, &[(slots[0], "plank"), (slots[1], "plank")]);
            assert_eq!(
                preview_name(&r, &inventory).as_deref(),
                Some("stick"),
                "{slots:?}"
            );
        }
    }
}
