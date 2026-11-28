use std::{fs::read_to_string, path::Path};

use nortech_core::registry::BlockRegistry;
use ron::extensions::Extensions;

#[derive(Debug)]
pub enum RegistryError {
    Io(std::io::Error),
    Parse(ron::error::SpannedError),
}

pub fn registry_from_ron_file(
    path: impl AsRef<Path>,
) -> Result<BlockRegistry, RegistryError> {
    let s = read_to_string(path).map_err(|err| RegistryError::Io(err))?;
    let options = ron::Options::default()
        .with_default_extension(Extensions::IMPLICIT_SOME);
    options.from_str(&s).map_err(|err| RegistryError::Parse(err))
}
