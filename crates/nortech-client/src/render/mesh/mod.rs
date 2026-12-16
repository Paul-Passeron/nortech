use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, VertexAttributeValues},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use nortech_core::meshing::MeshData;

#[cfg(test)]
mod test;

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
            .map(|normal| {
                [normal[0] as f32, normal[1] as f32, normal[2] as f32]
            })
            .collect(),
    )
}

fn get_mesh_data_uvs(mesh_data: &MeshData) -> VertexAttributeValues {
    VertexAttributeValues::Float32x2(
        mesh_data.uvs.iter().map(|uv| [uv[0] as f32, uv[1] as f32]).collect(),
    )
}

fn get_mesh_data_indices(mesh_data: &MeshData) -> Indices {
    Indices::U32(
        mesh_data.indices.iter().flat_map(|idx| idx.iter().copied()).collect(),
    )
}

fn get_mesh_data_texture_layers(mesh_data: &MeshData) -> VertexAttributeValues {
    VertexAttributeValues::Float32x2(
        mesh_data
            .texture_ids
            .iter()
            .zip(&mesh_data.sky_light)
            .map(|(&id, &sky_light)| [id as f32, sky_light])
            .collect(),
    )
}

pub fn mesh_data_to_bevy(mesh_data: &MeshData) -> Mesh {
    let mut mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );

    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        get_mesh_data_positions(mesh_data),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        get_mesh_data_normals(mesh_data),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, get_mesh_data_uvs(mesh_data));
    mesh.insert_indices(get_mesh_data_indices(mesh_data));
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_1,
        get_mesh_data_texture_layers(mesh_data),
    );

    mesh
}

const SHADER_ASSET_PATH: &str = "shaders/chunk.wesl";
const PREPASS_SHADER_ASSET_PATH: &str = "shaders/chunk_prepass.wesl";

pub type ChunkMaterial = ExtendedMaterial<StandardMaterial, ChunkExtension>;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct ChunkExtension {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    pub array_texture: Handle<Image>,
}

impl MaterialExtension for ChunkExtension {
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        PREPASS_SHADER_ASSET_PATH.into()
    }
}

pub fn chunk_material(array_texture: Handle<Image>) -> ChunkMaterial {
    ExtendedMaterial {
        base: StandardMaterial {
            perceptual_roughness: 1.0,
            reflectance: 0.0,
            alpha_mode: AlphaMode::Mask(0.5),
            ..default()
        },
        extension: ChunkExtension { array_texture },
    }
}
