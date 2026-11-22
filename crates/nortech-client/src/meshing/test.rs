use crate::{meshing::mesh_data_to_bevy, world::get_default_world_res};
use bevy::mesh::MeshCompressionArgs;
use nortech_core::meshing::build_chunk_mesh;

#[test]
fn default_chunks_mesh() {
    let default_world = get_default_world_res().0;
    for (_, chunk) in default_world.chunks() {
        let mesh_data = build_chunk_mesh(chunk);
        let bevy_mesh = mesh_data_to_bevy(&mesh_data);
        bevy_mesh
            .compressed_mesh(&MeshCompressionArgs::none())
            .ok()
            .unwrap();
    }
}
