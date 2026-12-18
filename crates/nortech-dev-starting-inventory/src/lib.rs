use nortech_core::{
    items::{ItemMetadata, ItemStack, ItemType},
    mods::{HookCtx, Mod},
    player::{PlayerId, PlayerPosition},
    registrar::Registrar,
    registry::items::ItemRegistry,
};

pub struct StartingInventory;

fn item(name: &str, count: u32, registry: &ItemRegistry) -> ItemStack {
    ItemStack {
        item: ItemType {
            id: registry.get_id(name).unwrap(),
            metadata: ItemMetadata::default(),
        },
        count: count.try_into().unwrap(),
    }
}

pub fn starting_inv(registry: &ItemRegistry) -> Vec<ItemStack> {
    vec![
        item("nortech:wood_pickaxe", 1, registry),
        item("nortech:iron_pickaxe", 1, registry),
        item("nortech:stone", 123, registry),
    ]
}

impl Mod for StartingInventory {
    fn namespace(&self) -> &'static str {
        "starting-inventory"
    }

    fn register(&self, _r: &mut Registrar) {}

    fn on_player_connected(
        &mut self,
        player: PlayerId,
        _name: String,
        _position: PlayerPosition,
        ctx: &mut HookCtx,
    ) {
        let items = starting_inv(&ctx.registries.items);
        ctx.give(player, items);
    }
}
