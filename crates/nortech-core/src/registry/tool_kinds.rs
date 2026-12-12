use serde::{Deserialize, Serialize};

use crate::registry::{Registry, RegistryId, RegistryObject};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ToolKindId(pub(crate) u16);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ToolKindDef {
    pub name: String,
}

impl RegistryId for ToolKindId {
    fn from_index(index: usize) -> Option<Self> {
        Some(Self(index.try_into().ok()?))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

impl RegistryObject for ToolKindDef {
    type Id = ToolKindId;

    fn name(&self) -> &str {
        &self.name
    }
}

pub type ToolKindRegistry = Registry<ToolKindDef>;
