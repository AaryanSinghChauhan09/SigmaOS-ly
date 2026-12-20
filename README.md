# SigmaOS-ly

TTY display manager configuration tool for SigmaOS — manages `ly`-style display-manager config (`ly.cfg`).

- **Category:** Desktop/UI
- **Engine:** display_manager
- **Language:** Rust

## Usage

```sh
sigmaos-ly <command>
```

Edits and validates the TTY login-manager configuration used by the SigmaOS display stack.

## Build & Test

```sh
cargo build
cargo test
```

Tests follow AAA pattern (`tests/integration_test.rs`).

Part of the SigmaOS multi-repository component ecosystem.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
