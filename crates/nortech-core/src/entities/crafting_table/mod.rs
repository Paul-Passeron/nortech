use serde::{Deserialize, Serialize};

use crate::{
    entities::{
        BlockCtx, BlockEntity, BlockEntityType, extension::BlockEntityExtension,
    },
    inventory::Inventory,
    items::{ItemMetadata, ItemStack, ItemType},
    menu::{ClickButton, MenuElement, MenuView, ProgressKind},
    player::PlayerId,
    registry::{
        Registries,
        recipes::{CraftingGrid, Recipe, RecipeRegistry},
    },
};

#[cfg(test)]
mod test;

const GRID_WIDTH: usize = 3;
const GRID_SIZE: usize = GRID_WIDTH * GRID_WIDTH;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CraftingTableSlot {
    Grid(u8),
    Output,
}

impl CraftingTableSlot {
    fn from_index(index: u16) -> Option<Self> {
        match usize::from(index) {
            i if i < GRID_SIZE => Some(Self::Grid(i as u8)),
            GRID_SIZE => Some(Self::Output),
            _ => None,
        }
    }

    const fn index(self) -> usize {
        match self {
            Self::Grid(idx) => idx as usize,
            Self::Output => GRID_SIZE,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraftingTableEntity {
    inventory: Inventory,
}

pub struct CraftingTable;

impl Default for CraftingTableEntity {
    fn default() -> Self {
        Self { inventory: Inventory::new(GRID_SIZE) }
    }
}

impl CraftingTableEntity {
    fn grid(&self) -> CraftingGrid {
        std::array::from_fn(|row| {
            std::array::from_fn(|col| {
                self.inventory.get(row * GRID_WIDTH + col).map(ItemStack::id)
            })
        })
    }

    fn preview(&self, recipes: &RecipeRegistry) -> Option<ItemStack> {
        let grid = self.grid();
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

    fn take_output(
        &mut self,
        registries: &Registries,
        held: &mut Option<ItemStack>,
    ) {
        let Some(result) = self.preview(&registries.recipes) else {
            return;
        };
        let new_held = match held {
            None => result,
            Some(h) if h.item == result.item => {
                let Some(count) = h.count.checked_add(result.count.get())
                else {
                    return;
                };
                if count > Inventory::get_stack_size(&registries.items, &h.item)
                {
                    return;
                }
                ItemStack { item: h.item.clone(), count }
            }
            Some(_) => return,
        };

        for slot in 0..GRID_SIZE {
            let _ = self.inventory.extract(slot, 1);
        }
        *held = Some(new_held);
    }

    fn grid_slots(&self) -> Vec<MenuElement> {
        Vec::from_fn(GRID_WIDTH, |row| {
            let first = row * GRID_WIDTH;
            MenuElement::Slots {
                colums: GRID_WIDTH as u8,
                first: first as u16,
                stacks: Vec::from_fn(GRID_WIDTH, |col| {
                    self.inventory.get(first + col).cloned()
                }),
            }
        })
    }
}

impl BlockEntity for CraftingTableEntity {
    fn tick(&mut self, _ctx: &mut BlockCtx<'_>) {}

    fn save(&self) -> Vec<u8> {
        bincode::serialize(self).unwrap()
    }

    fn on_use(
        &mut self,
        ctx: &mut BlockCtx<'_>,
        _by: PlayerId,
    ) -> Option<MenuView> {
        let preview = self.preview(&ctx.registries.recipes);
        Some(MenuView {
            title: "Crafting Table".to_owned(),
            elements: vec![MenuElement::Row(vec![
                MenuElement::Col(self.grid_slots()),
                MenuElement::Progress {
                    value: u16::from(preview.is_some()),
                    max: 1,
                    kind: ProgressKind::Arrow,
                },
                MenuElement::Slots {
                    colums: 1,
                    first: CraftingTableSlot::Output.index() as u16,
                    stacks: vec![preview],
                },
            ])],
        })
    }

    fn on_removed(&mut self, ctx: &mut BlockCtx<'_>) {
        self.drop_inventory(ctx);
    }

    fn inventory(&self) -> Option<&Inventory> {
        Some(&self.inventory)
    }

    fn inventory_mut(&mut self) -> Option<&mut Inventory> {
        Some(&mut self.inventory)
    }

    fn on_menu_click(
        &mut self,
        ctx: &mut BlockCtx<'_>,
        slot: u16,
        button: ClickButton,
        held: &mut Option<ItemStack>,
    ) {
        match CraftingTableSlot::from_index(slot) {
            Some(CraftingTableSlot::Grid(idx)) => {
                if let Ok(res) = self.inventory.click_slot(
                    idx.into(),
                    button,
                    held.clone(),
                    &ctx.registries.items,
                ) {
                    *held = res.held;
                }
            }
            Some(CraftingTableSlot::Output) => {
                self.take_output(ctx.registries, held);
            }
            None => {}
        }
    }
}

impl BlockEntityType for CraftingTable {
    fn create(&self) -> Box<dyn BlockEntity> {
        Box::new(CraftingTableEntity::default())
    }

    fn load(
        &self,
        bytes: &[u8],
    ) -> Result<Box<dyn BlockEntity>, Box<dyn std::error::Error>> {
        bincode::deserialize::<'_, CraftingTableEntity>(bytes)
            .map(|val| Box::new(val) as _)
            .map_err(|val| Box::new(val) as _)
    }
}
