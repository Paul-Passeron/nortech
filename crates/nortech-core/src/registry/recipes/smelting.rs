use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use crate::{
    BlockId,
    registry::{Registry, RegistryObject, items::ItemId},
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename = "Smelting")]
pub struct RawSmeltingRecipe {
    pub name: String,
    pub input: (String, NonZeroU32),
    pub output: (String, NonZeroU32),
    pub processing_time: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmeltingRecipe {
    pub name: String,
    pub input: (ItemId, NonZeroU32),
    pub output: (ItemId, NonZeroU32),
    pub processing_time: u16,
}

impl RawSmeltingRecipe {
    pub fn resolve<
        Block: RegistryObject<Id = BlockId>,
        Item: RegistryObject<Id = ItemId>,
    >(
        &self,
        _block_registry: &Registry<Block>,
        item_registry: &Registry<Item>,
    ) -> Option<SmeltingRecipe> {
        let input = item_registry.get_id(&self.input.0)?;
        let output = item_registry.get_id(&self.output.0)?;
        Some(SmeltingRecipe {
            name: self.name.clone(),
            input: (input, self.input.1),
            output: (output, self.output.1),
            processing_time: self.processing_time,
        })
    }
}
