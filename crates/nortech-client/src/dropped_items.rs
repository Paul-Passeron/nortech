use bevy::{platform::collections::HashMap, prelude::*};
use nortech_core::{BlockPos, items::ItemStack, protocol::DroppedItemId};

use crate::{
    net::NetPlugin, other_players::Snapshots, sets::ClientSet, world::WorldRes,
};

/// An item lying in the world, as told by the server. `Transform` is its
/// (smoothed) centre.
#[derive(Debug, Component)]
#[require(Snapshots, Transform)]
pub struct DroppedItem {
    pub id: DroppedItemId,
    pub stack: ItemStack,
}

/// Every dropped item the client knows about, so `net.rs` messages find their
/// entity in O(1).
#[derive(Debug, Default, Resource)]
struct DroppedItems(HashMap<DroppedItemId, Entity>);

#[derive(Debug, Clone, Message)]
pub struct DroppedItemAppeared {
    pub id: DroppedItemId,
    pub pos: Vec3,
    pub stack: ItemStack,
}

#[derive(Debug, Clone, Message)]
pub struct DroppedItemMoved {
    pub id: DroppedItemId,
    pub pos: Vec3,
}

/// `items` were merged into a single new item `new_id` at `pos`.
#[derive(Debug, Clone, Message)]
pub struct DroppedItemsMerged {
    pub items: [DroppedItemId; 2],
    pub new_id: DroppedItemId,
    pub pos: Vec3,
}

#[derive(Debug, Clone, Message)]
pub struct DroppedItemRemoved {
    pub id: DroppedItemId,
}

pub struct DroppedItemsPlugin;

impl Plugin for DroppedItemsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DroppedItems>()
            .add_message::<DroppedItemAppeared>()
            .add_message::<DroppedItemMoved>()
            .add_message::<DroppedItemsMerged>()
            .add_message::<DroppedItemRemoved>()
            .add_systems(
                Update,
                (
                    spawn_dropped_items,
                    move_dropped_items,
                    merge_dropped_items,
                    remove_dropped_items,
                    despawn_unloaded_dropped_items,
                    interpolate_dropped_items,
                )
                    .chain()
                    .in_set(ClientSet::Receive)
                    .after(NetPlugin::drain_server_messages),
            );
    }
}

fn spawn_one(
    commands: &mut Commands,
    known: &mut DroppedItems,
    id: DroppedItemId,
    pos: Vec3,
    stack: ItemStack,
) {
    let mut snapshots = Snapshots::default();
    snapshots.add_new(pos);
    let entity = commands
        .spawn((
            DroppedItem { id, stack },
            snapshots,
            Transform::from_translation(pos),
        ))
        .id();
    known.0.insert(id, entity);
}

/// Spawns an entity per new item. An item we already know (sent again with its
/// chunk) gets its stack and position updated instead.
fn spawn_dropped_items(
    mut commands: Commands,
    mut appeared: MessageReader<DroppedItemAppeared>,
    mut known: ResMut<DroppedItems>,
    mut items: Query<(&mut DroppedItem, &mut Snapshots)>,
) {
    for msg in appeared.read() {
        if let Some(&entity) = known.0.get(&msg.id)
            && let Ok((mut item, mut snapshots)) = items.get_mut(entity)
        {
            item.stack = msg.stack.clone();
            snapshots.add_new(msg.pos);
            continue;
        }
        spawn_one(
            &mut commands,
            &mut known,
            msg.id,
            msg.pos,
            msg.stack.clone(),
        );
    }
}

fn move_dropped_items(
    mut moved: MessageReader<DroppedItemMoved>,
    known: Res<DroppedItems>,
    mut items: Query<&mut Snapshots, With<DroppedItem>>,
) {
    for msg in moved.read() {
        // Moves of an item we haven't been told about are dropped.
        let Some(&entity) = known.0.get(&msg.id) else { continue };
        if let Ok(mut snapshots) = items.get_mut(entity) {
            snapshots.add_new(msg.pos);
        }
    }
}

/// Despawns both merged items and spawns the new one. Its stack is the sum of
/// the two, as the message doesn't carry it.
fn merge_dropped_items(
    mut commands: Commands,
    mut merged: MessageReader<DroppedItemsMerged>,
    mut known: ResMut<DroppedItems>,
    items: Query<&DroppedItem>,
) {
    for msg in merged.read() {
        let mut stack: Option<ItemStack> = None;
        for id in msg.items {
            let Some(entity) = known.0.remove(&id) else { continue };
            if let Ok(item) = items.get(entity) {
                stack = Some(match stack {
                    None => item.stack.clone(),
                    Some(mut s) => {
                        s.count =
                            s.count.saturating_add(item.stack.count.get());
                        s
                    }
                });
            }
            commands.entity(entity).despawn();
        }
        // Neither item was known: nothing to show until the server sends it.
        let Some(stack) = stack else { continue };
        spawn_one(&mut commands, &mut known, msg.new_id, msg.pos, stack);
    }
}

fn remove_dropped_items(
    mut commands: Commands,
    mut removed: MessageReader<DroppedItemRemoved>,
    mut known: ResMut<DroppedItems>,
) {
    for msg in removed.read() {
        if let Some(entity) = known.0.remove(&msg.id) {
            commands.entity(entity).despawn();
        }
    }
}

/// The server doesn't send a removal for items whose chunk this client
/// unloads: they go with their chunk, and are sent again with it.
fn despawn_unloaded_dropped_items(
    mut commands: Commands,
    mut known: ResMut<DroppedItems>,
    world: Res<WorldRes>,
    items: Query<(Entity, &DroppedItem, &Transform)>,
) {
    for (entity, item, transform) in &items {
        let p = transform.translation.floor().as_ivec3();
        if world.world.is_loaded(BlockPos::new(p.x, p.y, p.z).chunk()) {
            continue;
        }
        known.0.remove(&item.id);
        commands.entity(entity).despawn();
    }
}

fn interpolate_dropped_items(
    mut items: Query<(&mut Snapshots, &mut Transform), With<DroppedItem>>,
) {
    for (mut snapshots, mut transform) in &mut items {
        snapshots.sync();
        if let Some(pos) = snapshots.position_at(Snapshots::INTERP_DELAY) {
            transform.translation = pos;
        }
    }
}
