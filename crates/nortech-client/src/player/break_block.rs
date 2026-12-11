use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};
use nortech_core::BlockId;

use crate::{
    player::targetted_block::TargettedBlock, registry::BlockRegistryRes,
    world::WorldRes,
};

pub struct BreakOverlayPlugin;

#[derive(Debug, Default, Component)]
pub struct BreakOverlay {
    progress: f32, // [0-1]
}
impl BreakOverlay {
    const MATERIAL_COUNT: usize = 10;
}

#[derive(Debug, Default, Component, Deref, DerefMut)]
pub struct PreviousBreakOverlay(BreakOverlay);

#[derive(Debug, Resource)]
pub struct BreakOverlayMaterials {
    pub textures: [Handle<StandardMaterial>; BreakOverlay::MATERIAL_COUNT],
}

impl BreakOverlay {
    pub fn reset(&mut self) {
        self.progress = 0.0;
    }

    pub fn set(&mut self, progress: f32) {
        self.progress = progress.clamp(0.0, 1.0);
    }

    fn spawn(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mats: Res<BreakOverlayMaterials>,
    ) {
        commands.spawn((
            Transform::default(),
            BreakOverlay::default(),
            PreviousBreakOverlay::default(),
            Mesh3d(meshes.add(Cuboid::from_length(1.001))),
            MeshMaterial3d(mats.textures[0].clone()),
            // TODO: Once the feature is live, modify this and change the
            // progress :)
            Visibility::Hidden,
        ));
    }
}

impl BreakOverlayMaterials {
    fn register(
        mut commands: Commands,
        asset_server: Res<AssetServer>,
        mut materials: ResMut<Assets<StandardMaterial>>,
    ) {
        const N: usize = BreakOverlay::MATERIAL_COUNT;
        let textures =
            std::array::from_fn::<Handle<StandardMaterial>, N, _>(|i| {
                let path = format!(
                    "textures/blocks/destroy_stage/destroy_stage_{i}.png"
                );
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
}

impl BreakOverlay {
    fn update(
        mut overlay: Single<(
            &mut BreakOverlay,
            &mut PreviousBreakOverlay,
            &mut MeshMaterial3d<StandardMaterial>,
        )>,
        mats: Res<BreakOverlayMaterials>,
        time: Res<Time>,
        target: Res<TargettedBlock>,
        world: Res<WorldRes>,
        registry: Res<BlockRegistryRes>,
    ) {
        eprintln!("FUNCTION");
        let previous = overlay.1.index();
        let new = overlay.0.index();
        if new != previous {
            overlay.2.0 = mats.textures[new as usize].clone();
        }
        overlay.1.0.progress = overlay.0.progress;
        let Some(target) = target.0 else {
            eprintln!("No target");
            return;
        };
        let block = world.world.get_block_or_air(target.block);
        if block == BlockId::AIR {
            eprintln!("Is air");
            return;
        }
        let Some(def) = registry.get_from_id(block) else {
            eprintln!("No def");
            return;
        };
        let Some(hardness) = def.hardness else {
            eprintln!("No hardness");
            return;
        };
        if hardness <= 0.0 {
            eprintln!("hardness <= 0");
            return;
        }
        let progress = overlay.0.progress;
        overlay.0.set(progress + time.delta_secs() / hardness);
        eprintln!("HERE");
    }

    fn index(&self) -> usize {
        let l = Self::MATERIAL_COUNT as f32 - 1.0;
        let value = (self.progress * l).round() as usize;
        value.clamp(0, Self::MATERIAL_COUNT - 1)
    }
}

impl Plugin for BreakOverlayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (BreakOverlayMaterials::register, BreakOverlay::spawn).chain(),
        )
        .add_systems(Update, BreakOverlay::update);
    }
}
