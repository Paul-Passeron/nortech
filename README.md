# Nortech

Automation game loosely inspired by GregTech and Factorio

## Status

The game is a work-in-progress and still in very early stages !

![In-game screenshot](readme_assets/in-game.png)

It has some features though:
- Chunk meshing only faces not touching a solid block
- Client / Server architecture, allowing tcp-networking based multiplayer (!!!)
- Uses Bevy's PBR rendering
- AABB collisions
- Fly and walk + jump player movement modes
- Place and break blocks
- Naive infinite world generation using noise (a single biome, iron ore generating, ...)
- block registry, so adding blocks is as easy as adding them to the registry, adding their textures and using them in the engine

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
  -h, --help                   Print help
```

where `LOG_LEVEL` is either `info`, `warn` or `error`.
