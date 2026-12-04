use super::BlockCtx;
use crate::{
    entities::{BlockEntity, BlockEntityType},
    items::{Inventory, ItemMetadata, ItemStack, ItemType, SlotRule},
    menu::{MenuElement, MenuView, ProgressKind},
    player::PlayerId,
};

const MAX_PROGRESS: u16 = 100;
const INVENTORY_SIZE: usize = 2;

#[derive(Debug, Clone)]
pub struct FurnaceEntity {
    inventory: Inventory,

    progress: u16,
}

impl Default for FurnaceEntity {
    fn default() -> Self {
        let inventory = Inventory::new(INVENTORY_SIZE).with_slot_rule(
            FurnaceSlot::Output.index(),
            SlotRule::CannotInsertByClick,
        );
        Self { inventory, progress: Default::default() }
    }
}

pub struct Furnace;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FurnaceSlot {
    Input,
    Output,
}

impl BlockEntity for FurnaceEntity {
    fn tick(&mut self, ctx: &mut BlockCtx<'_>) {
        if self.input().is_none() && self.progress == 0 {
            return;
        }

        if self.progress != 0 {
            self.progress += 1;
        }

        let ingot = ctx.registries.items.get_id("iron_ingot").unwrap();
        let iron_ore = ctx.registries.items.get_id("iron_ore").unwrap();

        if self.progress >= MAX_PROGRESS {
            if self.output_is_full(ctx) {
                return;
            }
            self.progress = 0;
            let stack = ItemStack {
                item: ItemType {
                    id: ingot,
                    metadata: ItemMetadata { stack_size_override: None },
                },
                count: 1.try_into().unwrap(),
            };
            let _ = self.inventory.insert(
                &ctx.registries.items,
                FurnaceSlot::Output.index(),
                stack,
            );
            return;
        }
        if self.progress == 0 {
            if !self.input().is_some_and(|input| input.id() == iron_ore) {
                return;
            }
            self.progress += 1;
            let _ = self.inventory.extract(FurnaceSlot::Input.index(), 1);
        }
    }

    fn save(&self) -> Vec<u8> {
        // TODO: not used yet
        vec![]
    }

    fn on_use(
        &mut self,
        _ctx: &mut BlockCtx<'_>,
        _by: PlayerId,
    ) -> Option<MenuView> {
        Some(MenuView {
            title: "Furnace".into(),
            elements: vec![MenuElement::Row(vec![
                MenuElement::Slots {
                    colums: 1,
                    first: FurnaceSlot::Input.index() as u16,
                    stacks: vec![self.input().cloned()],
                },
                MenuElement::Progress {
                    value: self.progress,
                    max: MAX_PROGRESS,
                    kind: ProgressKind::Arrow,
                },
                MenuElement::Slots {
                    colums: 1,
                    first: FurnaceSlot::Output.index() as u16,
                    stacks: vec![self.output().cloned()],
                },
            ])],
        })
    }

    fn inventory(&self) -> Option<&Inventory> {
        Some(&self.inventory)
    }

    fn inventory_mut(&mut self) -> Option<&mut Inventory> {
        Some(&mut self.inventory)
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

    fn output_is_full(&self, ctx: &BlockCtx) -> bool {
        let Some(output) = self.output() else {
            return false;
        };
        let stack_size =
            Inventory::get_stack_size(&ctx.registries.items, &output.item);

        if output.count() != stack_size {
            return false;
        }

        let Some(acceptance) =
            self.inventory.slot_acceptance(FurnaceSlot::Output.index())
        else {
            return false;
        };

        if acceptance.count < output.count.get() as usize {
            return false;
        }

        true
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
