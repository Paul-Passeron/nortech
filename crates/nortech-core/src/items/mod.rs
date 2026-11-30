use std::{num::NonZeroU32, sync::Arc};

use serde::{Deserialize, Serialize};

use crate::registry::{Registry, RegistryId, RegistryObject};

#[cfg(test)]
mod test;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemId(pub u16);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemMetadata {
    stack_size_override: Option<NonZeroU32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemType {
    pub id: ItemId,
    pub metadata: ItemMetadata,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemStack {
    item: ItemType,
    count: NonZeroU32,
}

pub struct SlotAcceptance {
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SlotRule {
    Any,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Inventory {
    slots: Box<[Option<ItemStack>]>,
    slot_rules: Arc<[SlotRule]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemDef {
    pub name: String,
    pub default_stack_size: NonZeroU32,
}

impl RegistryId for ItemId {
    fn from_index(index: usize) -> Option<Self> {
        Some(Self(index.try_into().ok()?))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

impl RegistryObject for ItemDef {
    type Id = ItemId;

    fn name(&self) -> &str {
        &self.name
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InsertResponse {
    pub leftover: Option<ItemStack>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExtractResponse {
    pub removed: ItemStack,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InventoryError {
    InvalidSlot { max: usize, got: usize },
}

pub type InventoryResult<T> = Result<T, InventoryError>;

pub type ItemRegistry = Registry<ItemDef>;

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
        }
    }

    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    fn get_stack_size(
        &self,
        registry: &ItemRegistry,
        item: &ItemType,
    ) -> NonZeroU32 {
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
        let stack_size = self.get_stack_size(registry, &stack.item);
        if self.slot_count() <= slot {
            return Err(InventoryError::InvalidSlot {
                max: self.slot_count(),
                got: slot,
            });
        }
        let slot_opt = &self.slots[slot];
        let leftover = match slot_opt {
            Some(current) => {
                if current.item != stack.item {
                    Some(stack)
                } else {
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
                        let leftover_count = NonZeroU32::try_from(
                            wanted_stack_size.get() - stack_size.get(),
                        )
                        .unwrap();
                        Some(ItemStack {
                            item: stack.item,
                            count: leftover_count,
                        })
                    }
                }
            }
            None => {
                if stack.count <= stack_size {
                    self.slots[slot] = Some(stack);
                    None
                } else {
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
        _registry: &ItemRegistry,
        _slot: usize,
    ) -> InventoryResult<ExtractResponse> {
        todo!()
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
        registry: &ItemRegistry,
        slot: usize,
    ) -> InventoryResult<ExtractResponse> {
        self.preview_transaction(move |this| this.extract(registry, slot))
    }

    pub fn get(&self, slot: usize) -> Option<&ItemStack> {
        self.slots.get(slot)?.as_ref()
    }
}
