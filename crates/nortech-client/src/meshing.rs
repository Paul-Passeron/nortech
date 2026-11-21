use crate::world::get_default_world_res;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, MeshCompressionArgs, MeshVertexAttribute, VertexAttributeValues},
    prelude::*,
};
use nortech_core::meshing::{MeshData, build_chunk_mesh};

fn get_mesh_data_positions(mesh_data: &MeshData) -> VertexAttributeValues {
    VertexAttributeValues::Float32x3(
        mesh_data
            .positions
            .iter()
            .map(|pos| [pos[0] as f32, pos[1] as f32, pos[2] as f32])
            .collect(),
    )
}

fn get_mesh_data_normals(mesh_data: &MeshData) -> VertexAttributeValues {
    VertexAttributeValues::Float32x3(
        mesh_data
            .normals
            .iter()
            .map(|normal| [normal[0] as f32, normal[1] as f32, normal[2] as f32])
            .collect(),
    )
}

fn get_mesh_data_uvs(mesh_data: &MeshData) -> VertexAttributeValues {
    VertexAttributeValues::Float32x2(
        mesh_data
            .uvs
            .iter()
            .map(|uv| [uv[0] as f32, uv[1] as f32])
            .collect(),
    )
}

fn get_mesh_data_indices(mesh_data: &MeshData) -> Indices {
    Indices::U32(
        mesh_data
            .indices
            .iter()
            .flat_map(|idx| idx.iter().copied())
            .collect(),
    )
}

fn get_mesh_data_texture_ids(mesh_data: &MeshData) -> VertexAttributeValues {
    VertexAttributeValues::Uint16(mesh_data.texture_ids.iter().copied().collect())
}

pub const ATTRIBUTE_TEXTURE_ID: MeshVertexAttribute =
    MeshVertexAttribute::new("TextureId", 988540917, bevy::mesh::VertexFormat::Uint16);

pub fn mesh_data_to_bevy(mesh_data: &MeshData) -> Mesh {
    let mut mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, get_mesh_data_positions(mesh_data));

    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, get_mesh_data_normals(mesh_data));

    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, get_mesh_data_uvs(mesh_data));

    mesh.insert_indices(get_mesh_data_indices(mesh_data));

    mesh.insert_attribute(ATTRIBUTE_TEXTURE_ID, get_mesh_data_texture_ids(mesh_data));

    mesh
}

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
