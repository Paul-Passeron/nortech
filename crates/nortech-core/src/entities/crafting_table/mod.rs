use serde::{Deserialize, Serialize};

use super::BlockCtx;
use crate::{
    entities::{BlockEntity, BlockEntityType},
    inventory::{Inventory, SlotRule},
    items::ItemStack,
    menu::{ClickButton, MenuElement, MenuView, ProgressKind},
};

const GRID_SIZE: usize = 3 * 3;
const INVENTORY_SIZE: usize = GRID_SIZE + 1;

enum CraftingTableSlot {
    Grid(u8),
    Output,
}

impl CraftingTableSlot {
    fn grid(idx: u8) -> Option<Self> {
        if idx as usize >= GRID_SIZE {
            return None;
        }
        Some(Self::Grid(idx))
    }

    fn index(&self) -> usize {
        match self {
            CraftingTableSlot::Grid(idx) => *idx as usize,
            CraftingTableSlot::Output => GRID_SIZE,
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
        Self {
            inventory: Inventory::new(INVENTORY_SIZE).with_slot_rule(
                CraftingTableSlot::Output.index(),
                SlotRule::CannotInsertByClick,
            ),
        }
    }
}

impl CraftingTableEntity {
    fn grid_slots(&self) -> Vec<MenuElement> {
        let row = |n: usize| {
            Vec::from_fn(3, |i| self.inventory.get(3 * n + i).cloned())
        };
        Vec::from_fn(3, |i| MenuElement::Slots {
            colums: 3,
            first: (i * 3) as u16,
            stacks: row(i),
        })
    }

    fn output_slot(&self) -> MenuElement {
        MenuElement::Slots {
            colums: 1,
            first: 9,
            stacks: vec![self.inventory.get(9).cloned()],
        }
    }
}

impl BlockEntity for CraftingTableEntity {
    fn tick(&mut self, _ctx: &mut BlockCtx<'_>) {}

    fn save(&self) -> Vec<u8> {
        vec![]
    }

    fn on_use(
        &mut self,
        _ctx: &mut BlockCtx<'_>,
        _by: crate::player::PlayerId,
    ) -> Option<MenuView> {
        Some(MenuView {
            title: "Crafting Table".to_owned(),
            elements: vec![MenuElement::Row(vec![
                MenuElement::Col(self.grid_slots()),
                MenuElement::Progress {
                    value: 0,
                    max: 1,
                    kind: ProgressKind::Arrow,
                },
                self.output_slot(),
            ])],
        })
    }

    fn on_removed(&mut self, _ctx: &mut BlockCtx<'_>) {}

    fn inventory(&self) -> Option<&Inventory> {
        Some(&self.inventory)
    }

    fn inventory_mut(&mut self) -> Option<&mut Inventory> {
        Some(&mut self.inventory)
    }

    fn on_inventory_changed(&mut self, _ctx: &mut BlockCtx<'_>) {}

    fn on_menu_click(
        &mut self,
        ctx: &mut BlockCtx<'_>,
        slot: u16,
        button: ClickButton,
        held: &mut Option<ItemStack>,
    ) {
        let Some(inventory) = self.inventory_mut() else { return };
        if let Ok(res) = inventory.click_slot(
            slot.into(),
            button,
            held.clone(),
            &ctx.registries.items,
        ) && res.held != *held
        {
            *held = res.held;
            self.on_inventory_changed(ctx);
        }
        
    }
}

impl BlockEntityType for CraftingTable {
    fn create(&self) -> Box<dyn BlockEntity> {
        Box::new(CraftingTableEntity::default())
    }

    fn load(
        &self,
        _bytes: &[u8],
    ) -> Result<Box<dyn BlockEntity>, Box<dyn std::error::Error>> {
        Ok(Box::new(CraftingTableEntity::default()))
    }
}
