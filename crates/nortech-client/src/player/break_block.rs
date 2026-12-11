use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};
use nortech_core::{BlockId, raycast::RaycastHitInfo};

use crate::{
    player::targetted_block::{
        PreviousTargettedBlock, TargetedBlockPlugin, TargettedBlock,
    },
    registry::BlockRegistryRes,
    world::WorldRes,
};

pub struct BreakOverlayPlugin;

/// The block currently being broken and how far along it is.
#[derive(Debug, Clone, Copy)]
pub struct Breaking {
    pub target: RaycastHitInfo,
    progress: f32, // [0-1]
}

#[derive(Debug, Default, Resource, Deref, DerefMut)]
pub struct BreakingState(pub Option<Breaking>);

/// Marker for the overlay mesh, which only displays `BreakingState`.
#[derive(Debug, Default, Component)]
pub struct BreakOverlay;
impl BreakOverlay {
    const MATERIAL_COUNT: usize = 10;
}

#[derive(Debug, Default, Component, Deref, DerefMut)]
pub struct PreviousBreakOverlay(f32);

#[derive(Debug, Resource)]
pub struct BreakOverlayMaterials {
    pub textures: [Handle<StandardMaterial>; BreakOverlay::MATERIAL_COUNT],
}

impl Breaking {
    pub const fn new(target: RaycastHitInfo) -> Self {
        Self { target, progress: 0.0 }
    }

    pub const fn set(&mut self, progress: f32) {
        self.progress = progress.clamp(0.0, 1.0);
    }

    fn index(&self) -> usize {
        index_of(self.progress)
    }
}

fn index_of(progress: f32) -> usize {
    let l = BreakOverlay::MATERIAL_COUNT as f32 - 1.0;
    let value = (progress * l).round() as usize;
    value.clamp(0, BreakOverlay::MATERIAL_COUNT - 1)
}

impl BreakOverlay {
    fn spawn(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mats: Res<BreakOverlayMaterials>,
    ) {
        commands.spawn((
            Transform::default(),
            BreakOverlay,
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

impl BreakingState {
    fn update(
        mut state: ResMut<BreakingState>,
        target: Res<TargettedBlock>,
        previous_target: Res<PreviousTargettedBlock>,
        time: Res<Time>,
        world: Res<WorldRes>,
        registry: Res<BlockRegistryRes>,
    ) {
        eprintln!("FUNCTION");
        if previous_target.0.0 != target.0 {
            state.0 = target.0.map(Breaking::new);
        }
        let Some(breaking) = state.0.as_mut() else {
            eprintln!("No target");
            return;
        };
        let block = world.world.get_block_or_air(breaking.target.block);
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
        let progress = breaking.progress;
        breaking.set(progress + time.delta_secs() / hardness);
        eprintln!("HERE");
    }
}

impl BreakOverlay {
    fn update(
        mut overlay: Single<
            (
                &mut Transform,
                &mut PreviousBreakOverlay,
                &mut MeshMaterial3d<StandardMaterial>,
            ),
            With<BreakOverlay>,
        >,
        mats: Res<BreakOverlayMaterials>,
        state: Res<BreakingState>,
    ) {
        let Some(breaking) = state.0 else { return };
        *overlay.0 = Transform::from_translation(
            breaking.target.block.as_vec3() + Vec3::splat(0.5),
        );
        let previous = index_of(overlay.1.0);
        let new = breaking.index();
        if new != previous {
            overlay.2.0 = mats.textures[new].clone();
        }
        overlay.1.0 = breaking.progress;
    }
}

impl Plugin for BreakOverlayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (BreakOverlayMaterials::register, BreakOverlay::spawn).chain(),
        )
        .init_resource::<BreakingState>()
        .add_systems(
            Update,
            (BreakingState::update, BreakOverlay::update)
                .chain()
                .after(TargetedBlockPlugin::update_targeted_block),
        );
    }
}
