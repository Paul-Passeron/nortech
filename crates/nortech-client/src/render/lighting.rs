use bevy::{
    anti_alias::smaa::Smaa,
    camera::{Exposure, Hdr, visibility::RenderLayers},
    core_pipeline::tonemapping::Tonemapping,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    pbr::{DistanceFog, FogFalloff, ScreenSpaceAmbientOcclusion},
    post_process::bloom::Bloom,
    prelude::*,
    render::view::{ColorGrading, ColorGradingGlobal},
};

use crate::{
    player::movement::FlyCamera,
    render::{
        hand::HAND_RENDER_LAYER,
        sky::{SkyColors, SkyMaterial, sky_dome},
    },
};

pub struct LightingPlugin;

impl LightingPlugin {
    const SUN_DIRECTION: Vec3 = Vec3::new(0.35, 0.55, 0.6);

    const SKY: SkyColors = SkyColors {
        zenith: LinearRgba::rgb(0.03, 0.12, 0.52),
        horizon: LinearRgba::rgb(0.3, 0.46, 0.78),
        sun: LinearRgba::rgb(1.0, 0.86, 0.66),
    };

    const SUN_COLOR: Color = Color::srgb(1.0, 0.95, 0.86);
    const SUN_ILLUMINANCE: f32 = 13_000.0;

    pub const EXPOSURE: Exposure = Exposure { ev100: 10.4 };
    pub const TONEMAPPING: Tonemapping = Tonemapping::AcesFitted;

    pub fn color_grading() -> ColorGrading {
        ColorGrading {
            global: ColorGradingGlobal { post_saturation: 1.05, ..default() },
            ..default()
        }
    }

    const AMBIENT: GlobalAmbientLight = GlobalAmbientLight {
        color: Color::srgb(0.68, 0.8, 1.0),
        brightness: 3_500.0,
        affects_lightmapped_meshes: true,
    };

    const FOG_START: f32 = 48.0;
    const FOG_END: f32 = 92.0;

    fn spawn_sun(mut commands: Commands) {
        let shadows = CascadeShadowConfigBuilder {
            num_cascades: 4,
            first_cascade_far_bound: 12.0,
            maximum_distance: Self::FOG_END,
            overlap_proportion: 0.25,
            ..default()
        };
        commands.spawn((
            DirectionalLight {
                color: Self::SUN_COLOR,
                illuminance: Self::SUN_ILLUMINANCE,
                shadow_maps_enabled: true,
                ..default()
            },
            shadows.build(),
            Transform::from_translation(Self::SUN_DIRECTION)
                .looking_at(Vec3::ZERO, Vec3::Y),
            RenderLayers::from_layers(&[0, HAND_RENDER_LAYER]),
        ));
    }

    fn setup_camera(
        add: On<Add<FlyCamera>>,
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut sky_materials: ResMut<Assets<SkyMaterial>>,
    ) {
        let sky = sky_materials
            .add(SkyMaterial::new(&Self::SKY, Self::SUN_DIRECTION));
        commands
            .entity(add.entity)
            .insert((
                Hdr,
                Msaa::Off,
                Self::EXPOSURE,
                Self::TONEMAPPING,
                Self::color_grading(),
                Smaa::default(),
                Bloom { intensity: 0.08, ..Bloom::NATURAL },
                ScreenSpaceAmbientOcclusion::default(),
                DistanceFog {
                    color: Self::SKY.horizon.into(),
                    falloff: FogFalloff::Linear {
                        start: Self::FOG_START,
                        end: Self::FOG_END,
                    },
                    ..default()
                },
            ))
            .with_child(sky_dome(&mut meshes, sky));
    }
}

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Self::AMBIENT)
            .insert_resource(DirectionalLightShadowMap { size: 4096 })
            .add_systems(Startup, Self::spawn_sun)
            .add_observer(Self::setup_camera);
    }
}
