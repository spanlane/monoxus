<p align="center">
  <img src="https://raw.githubusercontent.com/spanlane/monoxus/main/assets/icon.svg" alt="monoxus logo" width="160" height="160" />
</p>

<h1 align="center">monoxus</h1>

<p align="center">
  <strong>Headless Dioxus primitives and shared foundations for accessible, composable component systems.</strong>
</p>

<p align="center">
  <a href="https://crates.io/crates/monoxus"><img src="https://img.shields.io/crates/v/monoxus.svg" alt="Crates.io" /></a>
  <a href="https://docs.rs/monoxus"><img src="https://docs.rs/monoxus/badge.svg" alt="docs.rs" /></a>
  <a href="https://github.com/spanlane/monoxus/blob/main/LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" alt="License" /></a>
</p>

---

Headless, WAI-ARIA compliant Dioxus (`0.8.0-alpha.4`) UI primitives and shared foundations for Web (WASM) and Blitz Native applications, built on [`ui-sdk`](https://github.com/spanlane/ui-sdk) and [`oxidase`](https://github.com/spanlane/oxidase).

## Overview

`monoxus` exposes a unified PascalCase namespace API (`use monoxus::{Button, Dialog, Drawer, Select};`) where root components live at `{Component}` and sub-parts, prop types, associated enums, and hooks live under `{Component}::*`:

- **Core Foundations (`monoxus::foundation`, `monoxus::host`, `monoxus::kernel`, `monoxus::Agent`, `monoxus::MonoxusConfig`)**:
  - Controllable state (`use_controllable_signal`), prop composition, stable IDs, overlay portals, presence transitions, focus scoping, outside dismissal, floating positioning, host capability abstractions, re-exported `ui_sdk::kernel`, and `Agent::Provider` / `Agent::Boundary` surfaces.
- **Headless Primitives**:
  - Covers atomic controls, disclosure, form inputs, navigation, overlays, menus, display primitives, and date/time pickers with Base UI / Radix-aligned behavior and WAI-ARIA semantics.
  - Browse the live, up-to-date component index on [monoxus.com](https://monoxus.com), [docs.rs/monoxus](https://docs.rs/monoxus), or the site source under [`site/`](site/README.md).

## Quick Start

On Web (WASM), no extra bootstrap or `[patch.crates-io]` overrides are required — launch directly with `dioxus::launch(App)`:

```toml
[dependencies]
dioxus = "0.8.0-alpha.4"
monoxus = "0.5.0"
```

```rust
use dioxus::prelude::*;
use monoxus::Dialog;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        Dialog {
            Dialog::Trigger { "Open Dialog" }
            Dialog::Portal {
                Dialog::Backdrop {}
                Dialog::Popup {
                    Dialog::Title { "Settings" }
                    Dialog::Description { "Update your application preferences." }
                    Dialog::Close { "Close" }
                }
            }
        }
    }
}
```

## Platform Support & Features

### Web (`wasm32`, `default = []`)

- **Zero `blitz` dependency**: `blitz-*` and `dioxus-native` are strictly gated behind `cfg(not(target_arch = "wasm32"))` and the opt-in `native` feature.
- **Works out-of-the-box**: Builds directly against upstream `dioxus` (`0.8.0-alpha.4`) and `oxidase` (JS-free `web-sys` backend).
- **Known `dioxus 0.8.0-alpha.4` caveats**:
  - Opt-in `hidden_until_found: true` on `Accordion` / `Collapsible::Panel` is stripped on Web by stock `dioxus-interpreter-js 0.8.0-alpha.4` (standard `hidden: true` works cleanly).
  - SSR/SSG hydration can hit upstream [`DioxusLabs/dioxus#6086`](https://github.com/DioxusLabs/dioxus/issues/6086) (fixed upstream in [`#6087`](https://github.com/DioxusLabs/dioxus/pull/6087)); client-only Web SPA (`dioxus::launch(App)`) is unaffected.

### Blitz Native (opt-in `native` feature)

- Enabled via `--no-default-features --features native` (or `features = ["native"]` in `Cargo.toml`), which activates `oxidase/native` targeting the downstream Blitz fork (`https://github.com/spanlane/blitz.git`, consumed via pinned release tags such as `spanlane-main-v0.3.20`).
- **Dual-target `Cargo.toml` & `#[oxidase::main]` bootstrap**: Add `oxidase` alongside `monoxus` and gate both under a `native` feature:

```toml
[dependencies]
dioxus = "0.8.0-alpha.4"
monoxus = "0.5.0"
oxidase = "0.4.18"

[features]
default = ["web"]
web = ["dioxus/web"]
native = ["dioxus/native", "monoxus/native", "oxidase/native"]
```

```rust
use dioxus::prelude::*;

#[oxidase::main]
fn main() {
    dioxus::launch(App);
}
```

On Blitz Native, `#[oxidase::main]` wires the `oxidase` host runtime around your app root: initializing the `Document` context, wrapping the root in `HostedRootWrapper`, and bridging VSync `RedrawRequested` and window lifecycle events (`Occluded`, `Focused(false)`). On Web (`wasm32`), `#[oxidase::main]` is a zero-cost pass-through to `dioxus::launch(App)`. If your app calls `dioxus_native::launch_cfg` directly with custom `WindowAttributes` or `Config`, wire `oxidase::launch::HostedRootWrapper` and the window event hooks manually (see [`site/src/main.rs`](site/src/main.rs)).

- **Live Native Showcase**: Test all components in a live Blitz Native desktop window via `cd site && cargo run --features native` (see [`site/README.md`](site/README.md) for details).

- **Upstream-First Commitment**: The `spanlane/blitz` fork and optional upstream patches below are strictly temporary bridges for features not yet released upstream. As soon as equivalent capabilities land in upstream `DioxusLabs/blitz`, `DioxusLabs/dioxus`, or `winit`, `monoxus` will promptly adopt them and drop the corresponding fork/patch overrides.
- **Workspace-root `[patch.crates-io]` required**: Cargo does not propagate `[patch.crates-io]` from dependency crates (`oxidase`). Native consumer apps should add a workspace-root `[patch.crates-io]` pinning the matching `spanlane/blitz` release tag:

```toml
[patch.crates-io]
blitz-dom = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.20" }
blitz-traits = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.20" }
dioxus-native = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.20" }
```

### Optional Upstream Patches for Native Consumers (Outside `spanlane/blitz`)

The following optional fixes belong to separate upstream repositories (`DioxusLabs/dioxus` and `rust-windowing/winit`), so they cannot be merged into `spanlane/blitz`. When opting into either patch, Cargo requires a workspace-root `[patch.crates-io]` so `crates.io` and `git` instances unify across the dependency graph:

1. **Standalone `asset!()` without `dx` (`manganis`, `manganis-core`, `manganis-macro`, `dioxus-asset-resolver`)**: Upstream `dioxus` `0.8.0-alpha.4` expects `dx` to patch `bundled_path` or `CARGO_MANIFEST_DIR` (set by `cargo run`) to resolve source paths; running a `cargo build` binary directly without `CARGO_MANIFEST_DIR` fails to resolve `asset!()` assets. Tracked upstream at https://github.com/DioxusLabs/dioxus/pull/6025 (not required when running via `dx` or `cargo run`, or when inlining CSS with `include_str!`).
2. **macOS Korean IME Input-Source Switch Fix (`winit`, `winit-appkit` `0.31.0-beta.4`)**: Optional patch mitigating macOS Korean IME daemon cold-start timeout on input source switch and returning `nil` from `inputContext` when IME is disabled. Only needed for Native macOS apps hitting Korean IME issues until merged upstream.

## Workspace Layout & Development

- **Crate architecture**: The root `monoxus` crate is a thin facade re-exporting host-agnostic core helpers (`crates/monoxus-core`) and domain-scoped DOM crates (`crates/monoxus-dom-*`), keeping compile units balanced across domains.
- **Verification**: Run the canonical workspace check and native integration suite via `./scripts/verify.sh` (or target a single domain harness with `./scripts/verify.sh --skip-checks --test <domain>`).
- **Documentation & Storybooxus (`site/`)**: The excluded [`site/`](site/README.md) package hosts the official documentation, interactive demos, API Reference, and Storybooxus workbench.

## Related Crates

- [`ui-sdk`](https://github.com/spanlane/ui-sdk) — Pure-Rust `#![no_std]` headless UI kernel and state machines.
- [`oxidase`](https://github.com/spanlane/oxidase) — Cross-platform Web/Blitz DOM, geometry, and floating positioning engine.
- [`shadcn-dioxus`](https://github.com/spanlane/shadcn-dioxus) — Styled Dioxus component library built on `monoxus`.

## License

Dual-licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/spanlane/monoxus/blob/main/LICENSE-APACHE))
- MIT license ([LICENSE-MIT](https://github.com/spanlane/monoxus/blob/main/LICENSE-MIT))

at your option.
