use std::path::Path;

use nortech_core::{
    entities::{
        crafting_table::CraftingTable, furnace::Furnace, greeter::Greeter,
    },
    registrar::{Registrar, error::RegistrarError},
    registry::{Registries, entities::BlockEntityTypeRegistry},
};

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
