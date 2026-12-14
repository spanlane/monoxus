---
title: Getting Started
description: Install Monoxus in your Dioxus project, configure Web and Blitz Native targets, and run your first accessible primitive.
---

Install [monoxus](https://github.com/spanlane/monoxus) in a [Dioxus](https://dioxuslabs.com) project and build an accessible dialog that runs on both **Web (WASM)** and **[Blitz](https://github.com/DioxusLabs/blitz) Native** from a single codebase.

## Installation

Add [monoxus](https://crates.io/crates/monoxus) from [crates.io](https://crates.io/crates/monoxus):

```bash
cargo add monoxus
```

### Web (WASM)

For Web-only apps, no extra bootstrap or `[patch.crates-io]` overrides are required. Add [Dioxus](https://dioxuslabs.com) and [monoxus](https://github.com/spanlane/monoxus) and call `dioxus::launch`:

```toml
[dependencies]
dioxus = "0.8.0-alpha.4"
monoxus = "0.4.2"
```

```rust
use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}
```

### Blitz Native (Dual-Target Setup)

To run the same app on both **Web (WASM)** and **[Blitz](https://github.com/DioxusLabs/blitz) Native**, add [oxidase](https://github.com/spanlane/oxidase) and configure `web` and `native` features in `Cargo.toml`:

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

Annotate `fn main()` with `#[oxidase::main]`. On [Blitz](https://github.com/DioxusLabs/blitz) Native it wires the `Document` context, `HostedRootWrapper`, and VSync/window event bridges automatically; on Web it passes straight through to `dioxus::launch(App)`:

```rust
use dioxus::prelude::*;

#[oxidase::main]
fn main() {
    dioxus::launch(App);
}
```

Run either target without changing `Cargo.toml`:

```bash
# Web (WASM) — uses default "web" feature
dx serve --web

# Blitz Native — opts into the "native" feature
dx serve --native --no-default-features --features native
# or directly with Cargo:
cargo run --no-default-features --features native
```

> **Note:** Cargo does not propagate `[patch.crates-io]` from dependency crates. Apps targeting [Blitz](https://github.com/DioxusLabs/blitz) Native currently need this workspace-root `[patch.crates-io]` block:
>
> ```toml
> [patch.crates-io]
> blitz-shell = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
> blitz-dom = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
> blitz-traits = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
> blitz-paint = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
> dioxus-native = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
> dioxus-native-dom = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.14" }
> stylo = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
> stylo_traits = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
> stylo_atoms = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
> stylo_static_prefs = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
> stylo_dom = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
> selectors = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
> servo_arc = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
> stylo_malloc_size_of = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
> to_shmem = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
> to_shmem_derive = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
> stylo_derive = { git = "https://github.com/spanlane/stylo.git", tag = "spanlane-stylo-v0.25.0-dogfood.1" }
> ```
>
> If you use a custom `dioxus_native::launch_cfg` setup instead of `#[oxidase::main]`, wire `HostedRootWrapper` manually as shown in the [monoxus README](https://github.com/spanlane/monoxus#blitz-native-opt-in-native-feature).

## Minimal Example

Compose the compound parts of a primitive in RSX. Every part is unstyled by default and accepts standard `class`, `style`, and global HTML attributes:

```rust
use dioxus::prelude::*;
use monoxus::Dialog;

#[component]
pub fn EditProfileDialog() -> Element {
    rsx! {
        Dialog::Root {
            Dialog::Trigger { class: "btn", "Edit Profile" }
            Dialog::Portal {
                Dialog::Overlay { class: "dialog-overlay" }
                Dialog::Content { class: "dialog-content",
                    Dialog::Title { "Edit Profile" }
                    Dialog::Description {
                        "Update your display name and preferences."
                    }
                    Dialog::Close { class: "btn", "Done" }
                }
            }
        }
    }
}
```

## Style & Try It

Attach your own CSS (or Tailwind utility classes) using each part's `data-state` attribute to style open and closed states:

```css
.dialog-overlay[data-state="open"] {
  position: fixed;
  inset: 0;
  background: rgb(0 0 0 / 0.5);
}

.dialog-content[data-state="open"] {
  position: fixed;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  background: white;
  border-radius: 8px;
  padding: 24px;
}
```

Run the app and interact with the dialog. Out of the box, the primitive handles:

- **Escape dismissal**: Pressing `Escape` closes the dialog.
- **Focus trapping and restoration**: Tabbing stays inside `DialogContent` while open, and focus returns to `DialogTrigger` when closed.
- **Outside-click dismissal**: Clicking on the overlay outside the dialog closes it.
- **`data-state` styling hooks**: `DialogTrigger`, `DialogOverlay`, and `DialogContent` automatically toggle `data-state="open"` and `data-state="closed"` so CSS transitions and selectors stay in sync.

For styling patterns, see [Styling](/docs/guides/styling). For controlled state, `AsChildSlot`, portals, and RTL direction, see [Composition](/docs/guides/composition).
