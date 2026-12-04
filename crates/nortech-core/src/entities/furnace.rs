use super::BlockCtx;
use crate::{
    entities::{BlockEntity, BlockEntityType},
    items::{Inventory, ItemMetadata, ItemStack, ItemType, SlotRule},
    menu::{MenuElement, MenuView, ProgressKind},
    player::PlayerId,
    registry::recipes::{Recipe, RecipeId, smelting::SmeltingRecipe},
};

const INVENTORY_SIZE: usize = 2;

#[derive(Debug, Clone)]
pub struct FurnaceEntity {
    inventory: Inventory,
    progress: u16,

    current_recipe: Option<RecipeId>,
}

impl Default for FurnaceEntity {
    fn default() -> Self {
        let inventory = Inventory::new(INVENTORY_SIZE).with_slot_rule(
            FurnaceSlot::Output.index(),
            SlotRule::CannotInsertByClick,
        );
        Self { inventory, progress: Default::default(), current_recipe: None }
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
            self.current_recipe = None;
        }
        if self.input().is_none() && self.current_recipe.is_none() {
            return;
        }

        if self.input().is_some() && self.current_recipe.is_none() {
            let Some(matching_recipe) = self.get_matching_recipe(ctx) else {
                return;
            };
            self.current_recipe = Some(matching_recipe);
        }

        let Some(current_recipe_id) = self.current_recipe else {
            unreachable!()
        };
        let Some(Recipe::Smelting(current_recipe)) =
            ctx.registries.recipes.get_from_id(current_recipe_id)
        else {
            unreachable!()
        };

        if self.progress == 0 {
            let Some(input) = self.input() else {
                return;
            };
            if current_recipe.input.1 > input.count() {
                return;
            }

            let _ = self.inventory.extract(
                FurnaceSlot::Input.index(),
                current_recipe.input.1.get(),
            );
            self.progress += 1;
        } else {
            if self.progress == current_recipe.processing_time {
                self.progress = 0;

                let stack = ItemStack {
                    item: ItemType {
                        id: current_recipe.output.0,
                        metadata: ItemMetadata { stack_size_override: None },
                    },
                    count: current_recipe.output.1,
                };

                if !self
                    .inventory
                    .preview_insert(
                        &ctx.registries.items,
                        FurnaceSlot::Output.index(),
                        stack.clone(),
                    )
                    .is_ok_and(|out| out.leftover.is_none())
                {
                    return;
                }

                let _ = self.inventory.insert(
                    &ctx.registries.items,
                    FurnaceSlot::Output.index(),
                    stack,
                );
            } else {
                self.progress += 1;
            }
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
        let max_progress = self.max_progress(ctx).unwrap_or(1);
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
                    max: max_progress,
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

    fn on_inventory_changed(&mut self, ctx: &mut BlockCtx<'_>) {
        if self.input().is_none() && self.progress == 0 {
            self.current_recipe = None;
            return;
        }

        // TODO: figure out if that's the right move in regard to where progress
        // is
        if let Some(new_recipe) = self.get_matching_recipe(ctx) {
            self.current_recipe = Some(new_recipe);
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

    fn get_matching_recipe(&self, ctx: &BlockCtx<'_>) -> Option<RecipeId> {
        let input = self.input()?;

        let mut smelting_recipes = ctx.registries.recipes.iter().filter_map(
            |(id, entry)| match entry {
                Recipe::Smelting(smelting_recipe) => {
                    Some((id, smelting_recipe))
                }
            },
        );

        smelting_recipes.find_map(|(id, recipe)| {
            Self::is_matching_recipe(input, recipe).then_some(id)
        })
    }

    fn is_matching_recipe(input: &ItemStack, recipe: &SmeltingRecipe) -> bool {
        if recipe.input.0 != input.id() {
            return false;
        }
        if recipe.input.1 > input.count() {
            return false;
        }
        true
    }

    fn max_progress(&self, ctx: &BlockCtx<'_>) -> Option<u16> {
        let recipe_id = self.current_recipe?;
        let Some(Recipe::Smelting(recipe)) =
            ctx.registries.recipes.get_from_id(recipe_id)
        else {
            return None;
        };
        Some(recipe.processing_time)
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
