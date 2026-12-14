use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use crate::{
    BlockId,
    registry::items::{DEFAULT_DEFAULT_STACK_SIZE, ItemDef, ItemId},
};

pub mod dropped;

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
            fuel: None,
            tool_kind: None,
            speed_multiplier: 1.0,
            tier: None,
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
