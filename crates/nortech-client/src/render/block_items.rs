use bevy::{platform::collections::HashMap, prelude::*};
use nortech_core::{BlockId, meshing::build_block_mesh};

use crate::render::{mesh::mesh_data_to_bevy, textures::BlockTexturesRes};

#[derive(Default, Deref, DerefMut, Resource)]
pub struct BlockItemMeshes(HashMap<BlockId, Option<Handle<Mesh>>>);

/// Mesh of `block` as a cube of `BLOCK_SIZE` centred on the origin.
pub fn block_mesh(
    block: BlockId,
    size: f32,
    cache: &mut BlockItemMeshes,
    meshes: &mut Assets<Mesh>,
    textures: &BlockTexturesRes,
) -> Option<Handle<Mesh>> {
    cache
        .entry(block)
        .or_insert_with(|| {
            let data = build_block_mesh(textures, block)?;
            Some(
                meshes.add(
                    mesh_data_to_bevy(&data)
                        .translated_by(Vec3::splat(-0.5))
                        .scaled_by(Vec3::splat(size)),
                ),
            )
        })
        .clone()
}
