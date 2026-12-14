use serde::{Deserialize, Serialize};

use crate::registry::{Registry, RegistryId, RegistryObject};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TierId(pub(crate) u16);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TierDef {
    pub name: String,
    pub level: u32,
}

impl RegistryId for TierId {
    fn from_index(index: usize) -> Option<Self> {
        Some(Self(index.try_into().ok()?))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

impl RegistryObject for TierDef {
    type Id = TierId;

    fn name(&self) -> &str {
        &self.name
    }
}

pub type TierRegistry = Registry<TierDef>;
