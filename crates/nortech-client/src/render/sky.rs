use bevy::{
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, ShaderType,
        SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

const SHADER_ASSET_PATH: &str = "shaders/sky.wesl";

const SKY_RADIUS: f32 = 500.0;

pub struct SkyColors {
    pub zenith: LinearRgba,
    pub horizon: LinearRgba,
    pub sun: LinearRgba,
}

#[derive(Clone, Copy, ShaderType)]
struct SkyUniform {
    zenith: Vec4,
    horizon: Vec4,
    sun_color: Vec4,
    sun_direction: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct SkyMaterial {
    #[uniform(0)]
    uniform: SkyUniform,
}

impl SkyMaterial {
    pub fn new(colors: &SkyColors, sun_direction: Vec3) -> Self {
        Self {
            uniform: SkyUniform {
                zenith: colors.zenith.to_vec4(),
                horizon: colors.horizon.to_vec4(),
                sun_color: colors.sun.to_vec4(),
                sun_direction: sun_direction.normalize().extend(0.0),
            },
        }
    }
}

impl Material for SkyMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

pub fn sky_dome(
    meshes: &mut Assets<Mesh>,
    material: Handle<SkyMaterial>,
) -> impl Bundle {
    (
        Mesh3d(meshes.add(Sphere::new(SKY_RADIUS).mesh().uv(32, 18))),
        MeshMaterial3d(material),
        NotShadowCaster,
        NotShadowReceiver,
    )
}

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<SkyMaterial>::default());
    }
}
