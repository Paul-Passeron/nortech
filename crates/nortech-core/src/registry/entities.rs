use serde::{Deserialize, Serialize};

use crate::{
    entities::{BlockEntity, BlockEntityType},
    registry::{Registry, RegistryId, RegistryObject},
};

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
)]
pub struct BlockEntityTypeId(pub(crate) u32);

pub struct BlockEntityTypeEntry {
    pub name: String,
    pub ty: Box<dyn BlockEntityType>,
}

impl RegistryId for BlockEntityTypeId {
    fn from_index(index: usize) -> Option<Self> {
        Some(Self(index.try_into().ok()?))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

impl RegistryObject for BlockEntityTypeEntry {
    type Id = BlockEntityTypeId;

    fn name(&self) -> &str {
        &self.name
    }
}

pub type BlockEntityTypeRegistry = Registry<BlockEntityTypeEntry>;

impl BlockEntityTypeRegistry {
    pub fn create_from_id(
        &self,
        id: BlockEntityTypeId,
    ) -> Option<Box<dyn BlockEntity>> {
        Some(self.get_from_id(id)?.ty.create())
    }

    pub fn create_from_name(&self, name: &str) -> Option<Box<dyn BlockEntity>> {
        Some(self.get(name)?.ty.create())
    }

    pub fn insert_entity<T: BlockEntityType>(
        &mut self,
        name: impl Into<String>,
        ty: T,
    ) -> Result<BlockEntityTypeId, BlockEntityTypeEntry> {
        self.insert(BlockEntityTypeEntry {
            name: name.into(),
            ty: Box::new(ty),
        })
    }
}
