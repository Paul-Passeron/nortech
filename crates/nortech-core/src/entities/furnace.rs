use super::BlockCtx;
use crate::{
    entities::{BlockEntity, BlockEntityType},
    items::{Inventory, ItemMetadata, ItemStack, ItemType, SlotRule},
    menu::{ClickButton, MenuElement, MenuView, ProgressKind, SlotRef},
    player::PlayerId,
    protocol::MenuClickMsg,
    registry::items::DEFAULT_DEFAULT_STACK_SIZE,
};

const MAX_PROGRESS: u16 = 100;
const INVENTORY_SIZE: usize = 2;

#[derive(Debug, Clone)]
pub struct FurnaceEntity {
    inventory: Inventory,
    // TODO: Have a real recipe system. This is just to try it out
    progress: u16,
    opened: bool,
}

impl Default for FurnaceEntity {
    fn default() -> Self {
        let inventory = Inventory::new(INVENTORY_SIZE).with_slot_rule(
            FurnaceSlot::Output.index(),
            SlotRule::CannotInsertByClick,
        );
        Self { inventory, progress: Default::default(), opened: false }
    }
}

pub struct Furnace;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FurnaceSlot {
    Input,
    Output,
}

impl BlockEntity for FurnaceEntity {
    fn tick(&mut self, _ctx: &mut BlockCtx<'_>) {
        if self.progress == MAX_PROGRESS {
            self.progress = 0;
        } else {
            self.progress += 1;
        }
    }

    fn save(&self) -> Vec<u8> {
        // TODO: not used yet
        vec![]
    }

    fn on_use(
        &mut self,
        ctx: &mut BlockCtx<'_>,
        _by: PlayerId,
    ) -> Option<MenuView> {
        if !self.opened {
            // TODO: remove this
            // DEBUG: If in bad slot, then fill input slot with iron ingots :)
            let iron_ingot = ctx.registries.items.get_id("iron_ingot").unwrap();
            let item_type = ItemType {
                id: iron_ingot,
                metadata: ItemMetadata { stack_size_override: None },
            };
            let stack = ItemStack {
                item: item_type,
                count: DEFAULT_DEFAULT_STACK_SIZE,
            };
            let _ = self.inventory.insert(&ctx.registries.items, 0, stack);
            self.opened = true;
        }
        Some(MenuView {
            title: "Furnace".into(),
            elements: vec![MenuElement::Row(vec![
                MenuElement::Slots {
                    colums: 1,
                    stacks: vec![self.input().cloned()],
                },
                MenuElement::Progress {
                    value: self.progress,
                    max: MAX_PROGRESS,
                    kind: ProgressKind::Arrow,
                },
                MenuElement::Slots {
                    colums: 1,
                    stacks: vec![self.output().cloned()],
                },
            ])],
        })
    }

    fn on_menu_click(
        &mut self,
        _ctx: &mut BlockCtx<'_>,
        click: MenuClickMsg,
        held: &mut Option<ItemStack>,
    ) {
        // TODO: This only handles removing from the menu. Don't really know
        // how / where to keep the current "held" stack by the player.

        // TODO: I think that these operations are very common and should be
        // extracted into common helpers, as the inventory and different menus
        // will definitely need to use them

        let Some(slot) = Self::slot(&click.slot) else {
            return;
        };
        if held.is_none() {
            let Some(current_stack) = self.get_stack(slot) else { return };
            let extract_ammount = match click.button {
                ClickButton::Primary => current_stack.count.get(),
                ClickButton::Secondary => {
                    (current_stack.count.get() as f32 / 2.0).ceil() as u32
                }
            };
            // Not possible, I think ?
            if extract_ammount == 0 {
                return;
            }

            let Ok(response) =
                self.inventory.extract(slot.index(), extract_ammount)
            else {
                return;
            };

            let Some(removed) = response.removed else { return };

            println!("Removed from furnace: {removed:?}");
        } else {
            println!("Handle held item")
        }
    }
}

impl FurnaceSlot {
    fn index(self) -> usize {
        match self {
            FurnaceSlot::Input => 0,
            FurnaceSlot::Output => 1,
        }
    }
}

impl FurnaceEntity {
    fn input(&self) -> Option<&ItemStack> {
        self.get_stack(FurnaceSlot::Input)
    }

    fn output(&self) -> Option<&ItemStack> {
        self.get_stack(FurnaceSlot::Output)
    }

    fn get_stack(&self, slot: FurnaceSlot) -> Option<&ItemStack> {
        self.inventory.get(slot.index())
    }

    fn slot(slot_ref: &SlotRef) -> Option<FurnaceSlot> {
        if slot_ref.slot != 0 {
            return None;
        }
        if slot_ref.group == 0 {
            Some(FurnaceSlot::Input)
        } else if slot_ref.group == 1 {
            Some(FurnaceSlot::Output)
        } else {
            None
        }
    }
}

impl BlockEntityType for Furnace {
    fn create(&self) -> Box<dyn BlockEntity> {
        Box::new(FurnaceEntity::default())
    }

    fn load(
        &self,
        _bytes: &[u8],
    ) -> Result<Box<dyn BlockEntity>, Box<dyn std::error::Error>> {
        // TODO: load from serialized bytes
        Ok(Box::new(FurnaceEntity::default()))
    }
}
