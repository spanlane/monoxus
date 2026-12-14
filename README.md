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
  <a href="https://github.com/spanlane/monoxus/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License" /></a>
</p>

---

Headless, WAI-ARIA compliant Dioxus (`0.8.0-alpha.4`) UI primitives and shared foundations for Web (WASM) and Blitz Native applications, built on [`ui-sdk`](https://github.com/spanlane/ui-sdk) and [`oxidase`](https://github.com/spanlane/oxidase).

## Overview

`monoxus` exports 48 public headless accessible primitive families (plus the shared internal `menu` substrate) alongside runtime foundations:

- **Core Foundations (`monoxus::foundation`, `monoxus::kernel`, `monoxus::agent`)**:
  - Controllable state (`use_controllable_signal`), prop composition, stable IDs, overlay portals, presence, focus scoping, outside dismissal, floating positioning, `MonoxusConfig`, re-exported `ui_sdk::kernel`, and `Agent::Provider` / `Agent::Boundary` surfaces.
- **Atomic Primitives (re-exported at crate root)**:
  - `AccessibleIcon`, `AspectRatio`, `Button`, `Label`, `Meter`, `Separator`, `Toggle`, `VisuallyHidden`
- **Compound Primitives (PascalCase namespaces & snake_case modules)**:
  - **Disclosure**: `Accordion`, `Collapsible`
  - **Inputs**: `Checkbox`, `Combobox`, `Command`, `Field`, `PinInput`, `RadioGroup`, `RatingGroup`, `Select`, `Slider`, `Switch`, `ToggleGroup`
  - **Display**: `Avatar`, `Carousel`, `Pagination`, `Progress`, `Resizable`, `ScrollArea`
  - **Navigation**: `NavigationMenu`, `Tabs`, `Toolbar`
  - **Overlays**: `AlertDialog`, `Dialog`, `Drawer`, `HoverCard`, `Popover`, `Toast`, `Tooltip`
  - **Menus**: `ContextMenu`, `DropdownMenu`, `Menubar`
  - **Date & Time**: `Calendar`, `DateField`, `DatePicker`, `DateRangeField`, `DateRangePicker`, `RangeCalendar`, `TimeField`, `TimeRangeField`

## Quick Start

On Web (WASM), no extra bootstrap or `[patch.crates-io]` overrides are required — launch directly with `dioxus::launch(App)`:

```toml
[dependencies]
dioxus = "0.8.0-alpha.4"
monoxus = "0.4.2"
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
        Dialog::Root {
            Dialog::Trigger { "Open Dialog" }
            Dialog::Portal {
                Dialog::Overlay {}
                Dialog::Content {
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

### Blitz Native (opt-in `native` feature)

- Enabled via `--no-default-features --features native` (or `features = ["native"]` in `Cargo.toml`), which activates `oxidase/native` targeting the downstream Blitz fork (`https://github.com/spanlane/blitz.git`, consumed via pinned release tags such as `spanlane-main-v0.3.14`).
- **Dual-target `Cargo.toml` & `#[oxidase::main]` bootstrap**: Add `oxidase` alongside `monoxus` and gate both under a `native` feature:

```toml
[dependencies]
dioxus = "0.8.0-alpha.4"
monoxus = "0.4.2"
oxidase = "0.4.15"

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

On Blitz Native, `#[oxidase::main]` wires the `oxidase` host runtime around your app root: initializing the `Document` context, wrapping the root in `HostedRootWrapper`, and bridging VSync `RedrawRequested` and window lifecycle events (`Occluded`, `Focused(false)`). On Web (`wasm32`), `#[oxidase::main]` is a zero-cost pass-through to `dioxus::launch(App)`. If your app calls `dioxus_native::launch_cfg` directly with custom `WindowAttributes` or `Config`, wire `oxidase::launch::HostedRootWrapper` and the window event hooks manually (see [`examples/playground/main.rs`](examples/playground/main.rs)).

- **Upstream-First Commitment**: The `spanlane/blitz` fork and optional upstream patches below are strictly temporary bridges for features not yet released upstream. As soon as equivalent capabilities land in upstream `DioxusLabs/blitz`, `DioxusLabs/dioxus`, or `winit`, `monoxus` will promptly adopt them and drop the corresponding fork/patch overrides.
- **Workspace-root `[patch.crates-io]` required**: Cargo does not propagate `[patch.crates-io]` from dependency crates (`oxidase`). Native consumer apps should add a workspace-root `[patch.crates-io]` pinning the matching `spanlane/blitz` and `spanlane/stylo` release tags:

```toml
[patch.crates-io]
blitz-shell = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
blitz-dom = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
blitz-traits = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
blitz-paint = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
dioxus-native = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
dioxus-native-dom = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
stylo = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
stylo_traits = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
stylo_atoms = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
stylo_static_prefs = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
stylo_dom = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
selectors = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
servo_arc = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
stylo_malloc_size_of = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
to_shmem = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
to_shmem_derive = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
stylo_derive = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
```

### Optional Upstream Patches for Native Consumers (Outside `spanlane/blitz`)

The following optional fixes belong to separate upstream repositories (`DioxusLabs/dioxus` and `rust-windowing/winit`), so they cannot be merged into `spanlane/blitz`. When opting into either patch, Cargo requires a workspace-root `[patch.crates-io]` so `crates.io` and `git` instances unify across the dependency graph:

1. **Standalone `asset!()` without `dx` (`manganis`, `manganis-core`, `manganis-macro`, `dioxus-asset-resolver`)**: Upstream `dioxus` `0.8.0-alpha.4` expects `dx` to patch `bundled_path` or `CARGO_MANIFEST_DIR` (set by `cargo run`) to resolve source paths; running a `cargo build` binary directly without `CARGO_MANIFEST_DIR` fails to resolve `asset!()` assets. Tracked upstream at https://github.com/DioxusLabs/dioxus/pull/6025 (not required when running via `dx` or `cargo run`, or when inlining CSS with `include_str!`).
2. **macOS Korean IME Input-Source Switch Fix (`winit`, `winit-appkit` `0.31.0-beta.4`)**: Optional patch mitigating macOS Korean IME daemon cold-start timeout on input source switch and returning `nil` from `inputContext` when IME is disabled. Only needed for Native macOS apps hitting Korean IME issues until merged upstream.

## Related Crates

- [`ui-sdk`](https://github.com/spanlane/ui-sdk) — Pure-Rust `#![no_std]` headless UI kernel and state machines.
- [`oxidase`](https://github.com/spanlane/oxidase) — Cross-platform Web/Blitz DOM, geometry, and floating positioning engine.
- [`shadcn-dioxus`](https://github.com/spanlane/shadcn-dioxus) — Styled Dioxus component library built on `monoxus`.

## License

Licensed under the [MIT License](https://github.com/spanlane/monoxus/blob/main/LICENSE).
