# Pumpkin `fly_command` Plugin

A port of [CuzImClicks/Pumpkin_FlyCommand](https://github.com/CuzImClicks/Pumpkin_FlyCommand) to the newer Wasm based API of [Pumpkin](github.com/Pumpkin-MC/Pumpkin)

It introduces one new command: `/fly` that allows control over a player's ability to fly and what their flight speed is.

## Building

```sh
cargo build --release --target=wasm32-wasip2
```

The plugin will be output into `target/wasm32-wasip2/release/pumpkin_fly_plugin.wasm`

**NOTE**: This is currently built against a fork of Pumpkin that fixes a key issue. Will be updated to reference upstream once its merged in. It is not possible to build the plugin at this time without modifying `Cargo.toml`.
