# Nortech

Automation game loosely inspired by GregTech and Factorio

----
This is a mirror of https://codeberg.org/norezap/nortech

## Status

The game is a work-in-progress and still in very early stages !

![](readme_assets/in-game-multiplayer.png)
![In-game screenshot](readme_assets/in-game.png)

It has some features though:
- Chunk meshing only faces not touching a solid block
- Client / Server architecture
- TCP networking multiplayer with other players appearing as red boxes with nametags
- Uses Bevy's PBR rendering
- AABB collisions
- Fly and walk + jump player movement modes
- Place and break blocks
- Naive infinite world generation using noise (a single biome, iron ore generating, ...)
- Block registry, so adding blocks is as easy as adding them to the registry, adding their textures and using them in the engine
- Item registry, both registries use names to refer to each other and they are the linked together.
- Recipe registry that supports smelting, shaped and shapeless crafting, referring to the input and outputs items by name, resolved in a later pass as well.
- Furnace that accepts any smelting recipe and smelts it, burning fuel (coal and small coal) from its fuel slot. For now, iron ore can be smelted into iron ingots.
- Crafting table with a 3x3 grid, and a 2x2 crafting grid directly in the player inventory, both with a live output preview. Items left in the grid are dropped when the menu closes.
- Inventory UI and menu UI described by a view sent over the wire by the server. The furnace, the crafting table and the player inventory all use it.
- Dropped items: the player can throw items, broken blocks and furnaces drop their contents, and nearby items merge together and get picked up after a short delay.
- Dropped block items render as spinning cubes, and block item icons are rendered from an orthographic view of the block.

## Building
This game uses bevy, so you must first be able to run [bevy projects on your machine](https://bevy.org/learn/quick-start/getting-started/)

After that,
```sh
cargo build --all
```
Builds all crates and bins of the workspace.

## Running

To run the game, you can use the integrated server:
```sh
cargo run --bin nortech-client
```

Or connect to a running server, via tcp:
```sh
# Starting the server
cargo run --bin nortech-server -- <seed> <address>:<port>

# In another terminal, run the client
cargo run --bin nortech-client -- -a <address>:<port>
```

A quick, localhost working example would be:
```sh
cargo run --bin nortech-server 123456 127.0.0.1:1234
cargo run --bin nortech-client -- -a 127.0.0.1:1234
```

You can connect multiple clients to the same server.

## Usage

```
Usage: nortech-client [OPTIONS]

Options:
  -a, --addr <ADDR>
  -l, --log-level <LOG_LEVEL>
  -p, --player-name <PLAYER_NAME>
  -h, --help                       Print help
```

where `LOG_LEVEL` is either `info`, `warn` or `error`.

```
Nortech server, running the game logic headlessly

Usage: nortech-server [OPTIONS] --seed <SEED>

Options:
  -s, --seed <SEED>
  -a, --address <ADDRESS>  [default: 127.0.0.1:0]
  -h, --help               Print help
  -V, --version            Print version
```

## Controls

- `WASD` to move, `Space` to jump (or go up when flying), `Shift` to go down when flying
- `F` to toggle between fly and walk modes
- Left click to break a block, right click to place the held block or open a block entity's menu
- `1`-`8` to select a hotbar slot
- `E` to open / close the inventory, `Escape` to close a menu
- `Q` to drop one item from the selected slot, `Ctrl + Q` to drop the whole stack
- Hold `Shift` while right-clicking a block entity (furnace, crafting table) to place a block against it instead of opening it

With a gamepad (Xbox button names):
- Left stick to move (or to move the cursor in menus), right stick to look around
- `A` to jump (or go up when flying), `B` to go down when flying
- D-pad up to toggle between fly and walk modes
- Right trigger to break a block, left trigger to place the held block or open a block entity's menu
- Left / right bumper to select the previous / next hotbar slot
- `Y` to open / close the inventory
- In menus, `A` to left click, `X` to right click and `B` to close the menu
- Hold `B` with the left trigger to place a block against a block entity instead of opening it
