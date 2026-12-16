use serde::{Deserialize, Serialize};

use crate::{
    registry::{Registries, Registry, RegistryId, RegistryObject},
    world_gen::WorldGen,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub struct WorldGenId(pub(crate) u16);

type WorldGenBuilder = Box<dyn Fn(u32, &Registries) -> Box<dyn WorldGen>>;

pub struct WorldGenEntry {
    name: String,
    builder: WorldGenBuilder,
}

impl RegistryId for WorldGenId {
    fn from_index(index: usize) -> Option<Self> {
        Some(Self(index.try_into().ok()?))
    }

    fn index(self) -> usize {
        self.0.into()
    }
}

impl RegistryObject for WorldGenEntry {
    type Id = WorldGenId;

    fn name(&self) -> &str {
        &self.name
    }
}

pub type WorldGenRegistry = Registry<WorldGenEntry>;

impl WorldGenRegistry {
    pub fn insert_world_gen<G: WorldGen + 'static>(
        &mut self,
        name: impl Into<String>,
        builder: impl Fn(u32, &Registries) -> G + 'static,
    ) -> Result<WorldGenId, WorldGenEntry> {
        self.insert(WorldGenEntry {
            name: name.into(),
            builder: Box::new(move |seed, registries| {
                Box::new(builder(seed, registries))
            }),
        })
    }

    /// Builds the generator registered as `name`, or `None` if there is none.
    pub fn build(
        &self,
        name: &str,
        seed: u32,
        registries: &Registries,
    ) -> Option<Box<dyn WorldGen>> {
        Some((self.get(name)?.builder)(seed, registries))
    }
}
