# SigmaOS-xapp

XApp shared library (GTK widgets & helpers)

- **Category:** Developer Tools
- **Engine:** xapp_lib
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
```

Part of the SigmaOS multi-repository component ecosystem.

## Commands

`sigmaos-xapp` — Per-application defaults store.

- `set/get/unset/keys/list/reset`
- `path` — print state file location

State persists as JSON under `$XDG_STATE_HOME/sigmaos/`.
