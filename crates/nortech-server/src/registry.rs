use std::{any::type_name, path::Path};

use nortech_core::{
    entities::{
        crafting_table::CraftingTable, furnace::Furnace, greeter::Greeter,
    },
    registrar::{Registrar, error::RegistrarError},
    registry::{
        Registries, RegistryObject,
        entities::{BlockEntityTypeEntry, BlockEntityTypeRegistry},
    },
};

#[derive(Debug)]
pub enum RegistryError {
    Io(std::io::Error),
    Parse(ron::error::SpannedError),
    Unknown { registry: String, key: String },
    Duplicate { registry: String, key: String },
    InvalidRecipe,
}

impl RegistryError {
    pub fn unknown<T: RegistryObject>(name: impl Into<String>) -> Self {
        Self::Unknown { registry: type_name::<T>().into(), key: name.into() }
    }

    pub fn duplicate<T: RegistryObject>(name: impl Into<String>) -> Self {
        Self::Duplicate { registry: type_name::<T>().into(), key: name.into() }
    }
}

// TODO: This will be handled by a central registrar of some kind, so that the
// game, and potentially mods will be able to register their own entities, ...
pub fn get_default_entity_registry()
-> Result<BlockEntityTypeRegistry, RegistryError> {
    let mut entities = BlockEntityTypeRegistry::new();

    entities.insert_entity("greeter", Greeter).map_err(|err| {
        RegistryError::duplicate::<BlockEntityTypeEntry>(err.name)
    })?;

    entities.insert_entity("furnace", Furnace).map_err(|err| {
        RegistryError::duplicate::<BlockEntityTypeEntry>(err.name)
    })?;

    entities.insert_entity("crafting_table", CraftingTable).map_err(|err| {
        RegistryError::duplicate::<BlockEntityTypeEntry>(err.name)
    })?;

    Ok(entities)
}

pub fn get_linked_registries(
    data_dir: impl AsRef<Path>,
) -> Result<(Registries, BlockEntityTypeRegistry), Vec<RegistrarError>> {
    let mut r = Registrar::new();
    r.add_data_dir("nortech", data_dir)?;
    r.register_entity("nortech", "greeter", Greeter).map_err(|x| vec![x])?;
    r.register_entity("nortech", "furnace", Furnace).map_err(|x| vec![x])?;
    r.register_entity("nortech", "crafting_table", CraftingTable)
        .map_err(|x| vec![x])?;
    r.link()
}
