use bevy::{
    anti_alias::smaa::smaa,
    core_pipeline::{
        Core3dSystems,
        fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin},
        tonemapping::tonemapping,
    },
    ecs::{schedule::ScheduleConfigs, system::BoxedSystem},
    prelude::*,
    render::{
        RenderApp, extract_component::ExtractComponent,
        render_resource::ShaderType,
    },
    shader::ShaderRef,
    window::PrimaryWindow,
};

const SHADER_ASSET_PATH: &str = "shaders/crosshair.wesl";

pub struct CrosshairPlugin;

impl Plugin for CrosshairPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FullscreenMaterialPlugin::<Crosshair>::default())
            .add_observer(add_crosshair_to_camera)
            .add_systems(Update, sync_scale_factor);
    }
}

#[derive(Default, Component)]
pub struct CrosshairMarker;

#[derive(Component, ExtractComponent, Clone, Copy, ShaderType)]
#[extract_app(RenderApp)]
pub struct Crosshair {
    pub size: f32,
    pub thickness: f32,
    scale: f32,
    _padding: f32,
}

impl Default for Crosshair {
    fn default() -> Self {
        Self { size: 32.0, thickness: 4.0, scale: 1.0, _padding: 0.0 }
    }
}

impl FullscreenMaterial for Crosshair {
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }

    fn schedule_configs(
        system: ScheduleConfigs<BoxedSystem>,
    ) -> ScheduleConfigs<BoxedSystem> {
        // Post-process passes swap the view's textures, so they must not run
        // in parallel.
        system.in_set(Core3dSystems::PostProcess).after(tonemapping).after(smaa)
    }
}

fn add_crosshair_to_camera(
    add: On<Add<Camera3d>>,
    query: Query<(), With<CrosshairMarker>>,
    mut commands: Commands,
) {
    if !query.contains(add.entity) {
        return;
    }
    commands.entity(add.entity).insert(Crosshair::default());
}

fn sync_scale_factor(
    window: Single<&Window, With<PrimaryWindow>>,
    mut crosshairs: Query<&mut Crosshair>,
) {
    let scale = window.scale_factor();
    for mut crosshair in &mut crosshairs {
        if (crosshair.scale - scale).abs() > f32::EPSILON {
            crosshair.scale = scale;
        }
    }
}
