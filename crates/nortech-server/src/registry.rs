use std::{fs::read_to_string, path::Path};

use nortech_core::registry::{Registry, RegistryObject, blocks::BlockRegistry};
use ron::extensions::Extensions;
use serde::Deserialize;

#[derive(Debug)]
pub enum RegistryError {
    Io(std::io::Error),
    Parse(ron::error::SpannedError),
}

pub fn registry_from_ron_file(
    path: impl AsRef<Path>,
) -> Result<BlockRegistry, RegistryError> {
    let s = read_to_string(path).map_err(RegistryError::Io)?;
    let options = ron::Options::default()
        .with_default_extension(Extensions::IMPLICIT_SOME);
    options.from_str(&s).map_err(RegistryError::Parse)
}

pub fn plain_registry_from_ron_file<T>(
    path: impl AsRef<Path>,
) -> Result<Registry<T>, RegistryError>
where
    T: RegistryObject + for<'de> Deserialize<'de>,
{
    let s = read_to_string(path).map_err(RegistryError::Io)?;
    let options = ron::Options::default()
        .with_default_extension(Extensions::IMPLICIT_SOME);
    options.from_str(&s).map_err(RegistryError::Parse)
}
