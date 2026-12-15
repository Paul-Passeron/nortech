use std::{any::type_name, path::PathBuf};

use crate::registry::RegistryObject;

#[derive(Debug)]
pub enum RegistrarError {
    DataDirNotFound(PathBuf),
    InvalidObjectName(String),
    Io(std::io::Error),
    Parse(ron::error::SpannedError),
    Unknown { registry: String, key: String },
    Duplicate { registry: String, key: String },
    InvalidRecipe(String),
}

impl RegistrarError {
    pub fn unknown<T: RegistryObject>(name: impl Into<String>) -> Self {
        Self::Unknown { registry: type_name::<T>().into(), key: name.into() }
    }

    pub fn duplicate<T: RegistryObject>(name: impl Into<String>) -> Self {
        Self::Duplicate { registry: type_name::<T>().into(), key: name.into() }
    }
}
