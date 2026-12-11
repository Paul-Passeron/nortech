use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};

pub struct BreakOverlayPlugin;

#[derive(Debug, Component)]
pub struct BreakOverlay {
    progress: f32, // [0-1]
}

const BREAK_OVERLAY_MATERIAL_COUNT: usize = 10;

#[derive(Debug, Resource)]
pub struct BreakOverlayMaterials {
    pub textures: [Handle<StandardMaterial>; BREAK_OVERLAY_MATERIAL_COUNT],
}

fn spawn_break_overlay(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mats: Res<BreakOverlayMaterials>,
) {
    commands.spawn((
        Transform::default(),
        BreakOverlay { progress: 0.0 },
        Mesh3d(meshes.add(Cuboid::from_length(1.001))),
        MeshMaterial3d(mats.textures[0].clone()),
        // TODO: Once the feature is live, modify this and change the progress
        // :)
        Visibility::Hidden,
    ));
}

fn create_break_overlay_materials(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let textures = std::array::from_fn::<
        Handle<StandardMaterial>,
        BREAK_OVERLAY_MATERIAL_COUNT,
        _,
    >(|i| {
        let path =
            format!("textures/blocks/destroy_stage/destroy_stage_{i}.png");
        let image: Handle<Image> = asset_server
            .load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.sampler = ImageSampler::nearest();
            })
            .load(path);

        materials.add(StandardMaterial {
            base_color_texture: Some(image),
            alpha_mode: AlphaMode::Mask(0.5),
            ..default()
        })
    });
    commands.insert_resource(BreakOverlayMaterials { textures });
}

fn update_break_overlay(
    mut overlay: Single<(
        &mut BreakOverlay,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
    mats: Res<BreakOverlayMaterials>,
    time: Res<Time>,
) {
    let previous = overlay.0.get_in_range(0..10);
    overlay.0.progress += time.delta_secs();
    if overlay.0.progress >= 1.0 {
        overlay.0.progress = 0.0;
    }
    let new = overlay.0.get_in_range(0..10);
    if new != previous {
        overlay.1.0 = mats.textures[new as usize].clone();
    }
}

impl BreakOverlay {
    fn get_in_range(&self, r: std::ops::Range<i32>) -> i32 {
        let l = r.len() as f32 - 1.0;
        let value = self.progress.mul_add(l, r.start as f32).round() as i32;
        value.clamp(r.start, r.end - 1)
    }
}

impl Plugin for BreakOverlayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (create_break_overlay_materials, spawn_break_overlay).chain(),
        );
        app.add_systems(Update, update_break_overlay);
    }
}
