use bevy::{prelude::*, window::PrimaryWindow};
use nortech_core::items::ItemStack;

use crate::{
    sets::ClientSet,
    ui::{
        slots::{SlotStacks, SlotView, count, icon},
        theme::SLOT_SIZE,
    },
};

#[derive(Debug, Resource, Default)]
pub struct HeldStack(pub Option<ItemStack>);

#[derive(Component)]
struct HeldDisplay;

pub struct HeldPlugin;

impl HeldPlugin {
    fn spawn(mut commands: Commands) {
        let root = commands
            .spawn((
                HeldDisplay,
                SlotStacks(vec![None]),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(SLOT_SIZE),
                    height: px(SLOT_SIZE),
                    ..default()
                },
                GlobalZIndex(i32::MAX),
                Pickable::IGNORE,
            ))
            .id();
        commands.spawn((
            ChildOf(root),
            SlotView { source: root, index: 0 },
            Node { width: percent(100), height: percent(100), ..default() },
            Pickable::IGNORE,
            children![(icon(), Pickable::IGNORE), (count(), Pickable::IGNORE)],
        ));
    }

    fn sync(
        held: Res<HeldStack>,
        mut display: Single<&mut SlotStacks, With<HeldDisplay>>,
    ) {
        display.0 = vec![held.0.clone()];
    }

    fn follow_cursor(
        window: Single<&Window, With<PrimaryWindow>>,
        mut display: Single<&mut Node, With<HeldDisplay>>,
    ) {
        let Some(cursor) = window.cursor_position() else { return };
        display.left = px(cursor.x - SLOT_SIZE / 2.0);
        display.top = px(cursor.y - SLOT_SIZE / 2.0);
    }
}

impl Plugin for HeldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HeldStack>()
            .add_systems(Startup, Self::spawn)
            .add_systems(
                Update,
                (
                    Self::sync.run_if(resource_changed::<HeldStack>),
                    Self::follow_cursor,
                )
                    .in_set(ClientSet::Ui),
            );
    }
}
