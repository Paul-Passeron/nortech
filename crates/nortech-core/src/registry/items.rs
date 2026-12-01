use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use crate::registry::{Registry, RegistryId, RegistryObject};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemId(pub u16);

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

pub type ItemRegistry = Registry<ItemDef>;
