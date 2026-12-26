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
monoxus = "0.5.0"
```

```rust
use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}
```

> **Known `dioxus 0.8.0-alpha.4` caveats:**
>
> - Opt-in `hidden_until_found: true` on `Accordion` / `Collapsible::Panel` is stripped on Web by stock `dioxus-interpreter-js 0.8.0-alpha.4` (standard `hidden: true` works cleanly).
> - SSR/SSG hydration can hit upstream [`DioxusLabs/dioxus#6086`](https://github.com/DioxusLabs/dioxus/issues/6086) (fixed upstream in [`#6087`](https://github.com/DioxusLabs/dioxus/pull/6087)); client-only Web SPA (`dioxus::launch(App)`) is unaffected.

### Blitz Native (Dual-Target Setup)

To run the same app on both **Web (WASM)** and **[Blitz](https://github.com/DioxusLabs/blitz) Native**, add [oxidase](https://github.com/spanlane/oxidase) and configure `web` and `native` features in `Cargo.toml`:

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
dx serve --desktop --renderer native --no-default-features --features native
# or directly with Cargo:
cargo run --no-default-features --features native
```

> **Note:** Cargo does not propagate `[patch.crates-io]` from dependency crates. Apps targeting [Blitz](https://github.com/DioxusLabs/blitz) Native currently need this workspace-root `[patch.crates-io]` block:
>
> ```toml
> [patch.crates-io]
> blitz-dom = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.20" }
> blitz-traits = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.20" }
> dioxus-native = { git = "https://github.com/spanlane/blitz.git", tag = "spanlane-main-v0.3.20" }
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
        Dialog {
            Dialog::Trigger { class: "btn", "Edit Profile" }
            Dialog::Portal {
                Dialog::Backdrop { class: "dialog-backdrop" }
                Dialog::Popup { class: "dialog-popup",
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
.dialog-backdrop[data-state="open"] {
  position: fixed;
  inset: 0;
  background: rgb(0 0 0 / 0.5);
}

.dialog-popup[data-state="open"] {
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
- **Focus trapping and restoration**: Tabbing stays inside `Dialog::Popup` while open, and focus returns to `Dialog::Trigger` when closed.
- **Outside-click dismissal**: Clicking on the backdrop outside the dialog closes it.
- **`data-state` styling hooks**: `Dialog::Trigger`, `Dialog::Backdrop`, and `Dialog::Popup` automatically toggle `data-state="open"` and `data-state="closed"` so CSS transitions and selectors stay in sync.

For styling patterns, see [Styling](/docs/guides/styling). For controlled state, `child` prop composition, portals, and RTL direction, see [Composition](/docs/guides/composition).
