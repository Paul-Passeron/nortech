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

#[cfg(test)]
mod test;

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
