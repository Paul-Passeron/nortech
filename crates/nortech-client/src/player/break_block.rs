use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};
use nortech_core::{
    BlockId, BlockPos,
    breaking::drop_info,
    items::ItemType,
    protocol::{AbortBreakingMsg, ClientMsg, StartBreakingMsg},
};

use crate::{
    logging::Logger,
    menus::InMenu,
    net::ClientConnectionRes,
    player::{
        Player, gamepad,
        inventory::{InventoryComponent, PlayerInventoryState},
        place_blocks::send_break_block_msg,
        targetted_block::{TargetedBlockPlugin, TargettedBlock},
    },
    registry::{BlockRegistryRes, ItemRegistryRes, TierRegistryRes},
    render::textures::asset_path,
    sets::ClientSet,
    world::{WorldRes, prediction::edits::PendingEdits},
};

pub struct BreakOverlayPlugin;

/// The block currently being broken and how far along it is.
#[derive(Debug, Clone)]
pub struct Breaking {
    pub pos: BlockPos,
    progress: f32, // [0-1]
    /// The held tool, or `None` for an empty hand or a non-tool item.
    tool: Option<ItemType>,
}

#[derive(Debug, Default, Resource, Deref, DerefMut)]
pub struct BreakingState(pub Option<Breaking>);

/// Marker for the overlay mesh, which only displays `BreakingState`.
#[derive(Debug, Default, Component)]
pub struct BreakOverlay;
impl BreakOverlay {
    const MATERIAL_COUNT: usize = 10;
}

#[derive(Debug, Resource)]
pub struct BreakOverlayMaterials {
    pub textures: [Handle<StandardMaterial>; BreakOverlay::MATERIAL_COUNT],
}

impl Breaking {
    pub const fn new(pos: BlockPos, tool: Option<ItemType>) -> Self {
        Self { pos, progress: 0.0, tool }
    }

    pub const fn set(&mut self, progress: f32) {
        self.progress = progress.clamp(0.0, 1.0);
    }

    fn index(&self) -> usize {
        let l = BreakOverlay::MATERIAL_COUNT as f32 - 1.0;
        let value = (self.progress * l).round() as usize;
        value.clamp(0, BreakOverlay::MATERIAL_COUNT - 1)
    }
}

impl BreakOverlay {
    fn spawn(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mats: Res<BreakOverlayMaterials>,
    ) {
        commands.spawn((
            Transform::default(),
            Self,
            Mesh3d(meshes.add(Cuboid::from_length(1.001))),
            MeshMaterial3d(mats.textures[0].clone()),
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
        let textures = std::array::from_fn::<Handle<StandardMaterial>, N, _>(
            |i| {
                let path = format!(
                    "nortech:textures/blocks/destroy_stage/destroy_stage_{i}.png"
                );
                let image: Handle<Image> = asset_server
                    .load_builder()
                    .with_settings(|settings: &mut ImageLoaderSettings| {
                        settings.sampler = ImageSampler::nearest();
                    })
                    .load(asset_path(&path));

                materials.add(StandardMaterial {
                    base_color_texture: Some(image),
                    alpha_mode: AlphaMode::Multiply,
                    ..default()
                })
            },
        );
        commands.insert_resource(Self { textures });
    }
}

impl BreakingState {
    /// Breaks the targeted block while the left button (or the gamepad's
    /// break button) is held: tells the server when breaking starts or stops,
    /// and breaks the block once progress is full. Changing the tool kind in
    /// hand restarts breaking.
    #[allow(clippy::too_many_arguments)]
    fn update(
        mut state: ResMut<Self>,
        mbs: Res<ButtonInput<MouseButton>>,
        gamepads: Query<&Gamepad>,
        target: Res<TargettedBlock>,
        time: Res<Time>,
        mut connection: ResMut<ClientConnectionRes>,
        world: ResMut<WorldRes>,
        edits: ResMut<PendingEdits>,
        logger: Res<Logger>,
        registry: Res<BlockRegistryRes>,
        tiers: Res<TierRegistryRes>,
        items: Res<ItemRegistryRes>,
        player: Single<
            (&InventoryComponent, &PlayerInventoryState),
            With<Player>,
        >,
    ) {
        let (inventory, inventory_state) = player.into_inner();
        let slot = inventory_state.selected_slot();
        let held = inventory.get(slot).map(|val| val.item.clone());
        let held_id = held.as_ref().map(|h| h.id);
        let break_held =
            mbs.pressed(MouseButton::Left) || gamepad::breaking(&gamepads);
        let target = if break_held { target.0.map(|t| t.block) } else { None };

        let tool = held.filter(|h| items.def(h.id).tool_kind.is_some());
        let current = state.0.as_ref().map(|b| (b.pos, b.tool.as_ref()));
        let wanted = target.map(|pos| (pos, tool.as_ref()));

        if current != wanted {
            if state.0.is_some() {
                send(&mut connection, &logger, AbortBreakingMsg {});
            }
            state.0 = target.map(|pos| Breaking::new(pos, tool.clone()));
            if let Some(pos) = target {
                send(&mut connection, &logger, StartBreakingMsg { pos });
            }
        }

        let Some(breaking) = state.0.as_mut() else { return };
        let block = world.world.get_block_or_air(breaking.pos);
        let Some(hardness) =
            registry.get_from_id(block).and_then(|def| def.hardness)
        else {
            return;
        };
        if block == BlockId::AIR || hardness <= 0.0 {
            return;
        }
        let speed_multiplier =
            drop_info(block, held_id, &items, &registry, &tiers).speed;
        let progress = breaking.progress;
        breaking.set(
            (time.delta_secs() / hardness).mul_add(speed_multiplier, progress),
        );
        if breaking.progress < 1.0 {
            return;
        }

        let pos = breaking.pos;
        state.0 = None;
        send_break_block_msg(
            connection,
            world,
            edits,
            logger,
            pos,
            BlockId::AIR,
            None,
        );
    }

    /// Opening a menu stops breaking.
    fn abort(
        mut state: ResMut<Self>,
        mut connection: ResMut<ClientConnectionRes>,
        logger: Res<Logger>,
    ) {
        if state.0.take().is_some() {
            send(&mut connection, &logger, AbortBreakingMsg {});
        }
    }
}

fn send(
    connection: &mut ClientConnectionRes,
    logger: &Logger,
    msg: impl Into<ClientMsg> + std::fmt::Debug,
) {
    if let Err(err) = connection.send(msg, logger) {
        logger.error(format!("Error sending breaking msg: {err:?}"));
    }
}

impl BreakOverlay {
    fn update(
        mut overlay: Single<
            (
                &mut Transform,
                &mut MeshMaterial3d<StandardMaterial>,
                &mut Visibility,
            ),
            With<Self>,
        >,
        mats: Res<BreakOverlayMaterials>,
        state: Res<BreakingState>,
    ) {
        let Some(breaking) = &state.0 else {
            *overlay.2 = Visibility::Hidden;
            return;
        };
        *overlay.2 = Visibility::Visible;
        *overlay.0 = Transform::from_translation(
            breaking.pos.as_vec3() + Vec3::splat(0.5),
        );
        let material = &mats.textures[breaking.index()];
        if overlay.1.0 != *material {
            overlay.1.0 = material.clone();
        }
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
            (
                BreakingState::update
                    .in_set(ClientSet::GameplayInput)
                    .after(TargetedBlockPlugin::update_targeted_block),
                BreakOverlay::update.in_set(ClientSet::Render),
            ),
        )
        .add_systems(OnEnter(InMenu), BreakingState::abort);
    }
}
