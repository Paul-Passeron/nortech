use bevy::{
    asset::RenderAssetUsages,
    material::{
        descriptor::RenderPipelineDescriptor,
        specialize::SpecializedMeshPipelineError,
    },
    mesh::{
        Indices, MeshVertexAttribute, MeshVertexBufferLayoutRef,
        VertexAttributeValues,
    },
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::AsBindGroup,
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

fn get_mesh_data_texture_ids(mesh_data: &MeshData) -> VertexAttributeValues {
    VertexAttributeValues::Uint32(mesh_data.texture_ids.clone())
}

pub const ATTRIBUTE_TEXTURE_ID: MeshVertexAttribute = MeshVertexAttribute::new(
    "TextureId",
    988_540_917,
    bevy::mesh::VertexFormat::Uint32,
);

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
        ATTRIBUTE_TEXTURE_ID,
        get_mesh_data_texture_ids(mesh_data),
    );

    mesh
}

const SHADER_ASSET_PATH: &str = "shaders/chunk.wesl";

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct ChunkMaterial {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    pub array_texture: Handle<Image>,
}

impl Material for ChunkMaterial {
    fn vertex_shader() -> bevy::shader::ShaderRef {
        SHADER_ASSET_PATH.into()
    }

    fn fragment_shader() -> bevy::shader::ShaderRef {
        SHADER_ASSET_PATH.into()
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vertex_layout = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
            ATTRIBUTE_TEXTURE_ID.at_shader_location(3),
        ])?;
        descriptor.vertex.buffers = vec![vertex_layout];
        Ok(())
    }

    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}
