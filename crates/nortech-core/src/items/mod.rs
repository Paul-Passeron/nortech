use std::{num::NonZeroU32, sync::Arc};

use serde::{Deserialize, Serialize};

use crate::{
    BlockId,
    registry::items::{
        DEFAULT_DEFAULT_STACK_SIZE, ItemDef, ItemId, ItemRegistry,
    },
};

#[cfg(test)]
mod test;

#[derive(
    Debug, Default, Clone, PartialEq, Eq, Hash, Serialize, Deserialize,
)]
pub struct ItemMetadata {
    pub stack_size_override: Option<NonZeroU32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemType {
    pub id: ItemId,
    pub metadata: ItemMetadata,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemStack {
    pub item: ItemType,
    pub count: NonZeroU32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SlotAcceptance {
    pub count: usize,
}

impl Default for SlotAcceptance {
    fn default() -> Self {
        Self { count: DEFAULT_DEFAULT_STACK_SIZE.get() as usize }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SlotRule {
    Any,
    CannotInsertByClick, // e.g. for outputs
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Inventory {
    slots: Box<[Option<ItemStack>]>,
    slot_rules: Arc<[SlotRule]>,
    slot_acceptance: Arc<[SlotAcceptance]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InsertResponse {
    pub leftover: Option<ItemStack>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExtractResponse {
    pub removed: Option<ItemStack>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InventoryError {
    InvalidSlot { max: usize, got: usize },
}

pub type InventoryResult<T> = Result<T, InventoryError>;

impl ItemRegistry {
    pub fn def(&self, item: ItemId) -> &ItemDef {
        self.get_from_id(item).unwrap()
    }

    pub fn name(&self, item: ItemId) -> &str {
        &self.def(item).name
    }

    pub fn default_stack_size(&self, item: ItemId) -> NonZeroU32 {
        self.def(item).default_stack_size
    }
}

impl Inventory {
    // TODO: create from builder instead ?
    pub fn new(size: usize) -> Self {
        Self {
            slots: (0..size).map(|_| None).collect(),
            slot_rules: (0..size).map(|_| SlotRule::Any).collect(),
            slot_acceptance: (0..size)
                .map(|_| SlotAcceptance::default())
                .collect(),
        }
    }

    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    fn get_stack_size(registry: &ItemRegistry, item: &ItemType) -> NonZeroU32 {
        item.metadata
            .stack_size_override
            .unwrap_or_else(|| registry.default_stack_size(item.id))
    }

    pub fn insert(
        &mut self,
        registry: &ItemRegistry,
        slot: usize,
        stack: ItemStack,
    ) -> InventoryResult<InsertResponse> {
        let stack_size = Self::get_stack_size(registry, &stack.item);
        if self.slot_count() <= slot {
            return Err(InventoryError::InvalidSlot {
                max: self.slot_count(),
                got: slot,
            });
        }
        let slot_opt = &self.slots[slot];
        let leftover = match slot_opt {
            Some(current) => {
                if current.item == stack.item {
                    let wanted_stack_size =
                        current.count.saturating_add(stack.count.get());
                    if wanted_stack_size <= stack_size {
                        self.slots
                            .get_mut(slot)
                            .unwrap()
                            .as_mut()
                            .unwrap()
                            .count = wanted_stack_size;
                        None
                    } else {
                        self.slots
                            .get_mut(slot)
                            .unwrap()
                            .as_mut()
                            .unwrap()
                            .count = stack_size;
                        let leftover_count = NonZeroU32::try_from(
                            wanted_stack_size.get() - stack_size.get(),
                        )
                        .unwrap();
                        Some(ItemStack {
                            item: stack.item,
                            count: leftover_count,
                        })
                    }
                } else {
                    Some(stack)
                }
            }
            None => {
                if stack.count <= stack_size {
                    self.slots[slot] = Some(stack);
                    None
                } else {
                    self.slots[slot] = Some(ItemStack {
                        item: stack.item.clone(),
                        count: stack_size,
                    });
                    let leftover_count = NonZeroU32::try_from(
                        stack.count.get() - stack_size.get(),
                    )
                    .unwrap();
                    Some(ItemStack { item: stack.item, count: leftover_count })
                }
            }
        };
        Ok(InsertResponse { leftover })
    }

    pub fn extract(
        &mut self,
        slot: usize,
        max_ammount: u32,
    ) -> InventoryResult<ExtractResponse> {
        if self.slot_count() <= slot {
            return Err(InventoryError::InvalidSlot {
                max: self.slot_count(),
                got: slot,
            });
        }

        if max_ammount == 0 {
            return Ok(ExtractResponse { removed: None });
        }

        let Some(the_slot) = self.get(slot) else {
            return Ok(ExtractResponse { removed: None });
        };

        if the_slot.count.get() <= max_ammount {
            let removed = std::mem::take(&mut self.slots[slot]);
            return Ok(ExtractResponse { removed });
        }

        self.slots[slot].as_mut().unwrap().count =
            (self.slots[slot].as_ref().unwrap().count.get() - max_ammount)
                .try_into()
                .unwrap();

        let item = self.slots[slot].as_ref().unwrap().item.clone();

        Ok(ExtractResponse {
            removed: Some(ItemStack {
                item,
                count: max_ammount.try_into().unwrap(),
            }),
        })
    }

    pub fn transaction<F, T, E>(&mut self, f: F) -> Result<T, E>
    where
        F: FnOnce(&mut Self) -> Result<T, E>,
    {
        let mut working = self.clone();
        let res = f(&mut working)?;
        *self = working;
        Ok(res)
    }

    pub fn preview_transaction<F, T, E>(&self, f: F) -> Result<T, E>
    where
        F: FnOnce(&mut Self) -> Result<T, E>,
    {
        let mut working = self.clone();
        let res = f(&mut working)?;
        Ok(res)
    }

    pub fn preview_insert(
        &self,
        registry: &ItemRegistry,
        slot: usize,
        stack: ItemStack,
    ) -> InventoryResult<InsertResponse> {
        self.preview_transaction(move |this| this.insert(registry, slot, stack))
    }

    pub fn preview_extract(
        &self,
        slot: usize,
        max_ammount: u32,
    ) -> InventoryResult<ExtractResponse> {
        self.preview_transaction(move |this| this.extract(slot, max_ammount))
    }

    pub fn get(&self, slot: usize) -> Option<&ItemStack> {
        self.slots.get(slot)?.as_ref()
    }
}

impl ItemDef {
    #[must_use]
    pub fn default_item_def(
        name: impl Into<String>,
        texture: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            default_stack_size: DEFAULT_DEFAULT_STACK_SIZE,
            texture: texture.into(),
            block: None,
        }
    }

    #[must_use]
    pub fn with_default_stack_size(self, size: NonZeroU32) -> Self {
        Self { default_stack_size: size, ..self }
    }

    #[must_use]
    pub fn for_block(self, name: impl Into<BlockId>) -> Self {
        Self { block: Some(name.into()), ..self }
    }
}

impl ItemStack {
    pub const fn id(&self) -> ItemId {
        self.item.id
    }

    pub const fn count(&self) -> NonZeroU32 {
        self.count
    }

    pub const fn item_type(&self) -> &ItemType {
        &self.item
    }

    pub const fn metadata(&self) -> &ItemMetadata {
        &self.item.metadata
    }
}
