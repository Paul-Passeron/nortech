use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use crate::registry::{Registry, RegistryId, RegistryObject};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemId(pub u16);

pub const DEFAULT_DEFAULT_STACK_SIZE: NonZeroU32 = NonZeroU32::new(64).unwrap();

fn get_default_stack_size() -> NonZeroU32 {
    DEFAULT_DEFAULT_STACK_SIZE
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemDef {
    pub name: String,

    #[serde(default = "get_default_stack_size")]
    pub default_stack_size: NonZeroU32,

    pub texture: String,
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
