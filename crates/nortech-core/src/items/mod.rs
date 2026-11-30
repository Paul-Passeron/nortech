use std::{num::NonZeroU32, sync::Arc};

use serde::{Deserialize, Serialize};

use crate::registry::{Registry, RegistryId, RegistryObject};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemId(pub u16);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemMetadata {
    max_stack_count: usize,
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

pub struct ItemDef {
    pub name: String,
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
        todo!()
    }
}

pub type ItemRegistry = Registry<ItemId>;

pub struct InsertResponse {
    pub leftover: ItemStack,
}

pub struct ExtractResponse {
    pub removed: ItemStack,
}

pub enum InventoryError {
    InvalidSlot { max: usize, got: usize },
}

pub type InventoryResult<T> = Result<T, InventoryError>;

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

    pub fn insert(
        &mut self,
        slot: usize,
        stack: ItemStack,
    ) -> InventoryResult<InsertResponse> {
        todo!()
    }

    pub fn extract(&mut self, slot: usize) -> InventoryResult<ExtractResponse> {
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
        slot: usize,
        stack: ItemStack,
    ) -> InventoryResult<InsertResponse> {
        self.preview_transaction(move |this| this.insert(slot, stack))
    }

    pub fn preview_extract(
        &self,
        slot: usize,
    ) -> InventoryResult<ExtractResponse> {
        self.preview_transaction(move |this| this.extract(slot))
    }
}
