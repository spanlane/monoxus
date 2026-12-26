---
title: Styling
description: Style Monoxus primitives using data-* state attributes, CSS custom properties, Tailwind CSS v4, or plain CSS.
---

Monoxus primitives ship with zero visual styles. Every component accepts `class` and `style` props and exposes semantic `data-*` attributes and CSS custom properties so you can style any state declaratively.

## Data Attributes

Primitives reflect their interactive state and layout geometry through standard `data-*` attributes:

| Attribute | Common Values | Emitted By |
|---|---|---|
| `data-state` | `"open"` / `"closed"`, `"active"` / `"inactive"`, `"checked"` / `"unchecked"` | `Dialog`, `Select`, `Tabs`, `Tooltip`, `Checkbox`, `Switch` |
| `data-side` | `"top"` \| `"right"` \| `"bottom"` \| `"left"` | `Tooltip::Positioner`, `Tooltip::Popup`, `Tooltip::Arrow`, `Select::Positioner`, `Popover::Positioner` |
| `data-align` | `"start"` \| `"center"` \| `"end"` | `Tooltip::Positioner`, `Tooltip::Popup`, `Tooltip::Arrow`, `Select::Positioner`, `Popover::Positioner` |
| `data-orientation` | `"horizontal"` \| `"vertical"` | `Tabs`, `Tabs::List`, `Tabs::Tab`, `Tabs::Panel`, `Separator` |
| `data-disabled` | `""` (empty string) when disabled, omitted when enabled | `Button`, `Dialog::Trigger`, `Select::Trigger`, `Select::Item`, `Tabs::Tab`, `Tooltip::Trigger` |
| `data-starting-style` / `data-ending-style` | `""` during enter first-frame or active exit transition; omitted when idle | `Dialog::Backdrop`, `Dialog::Popup`, `Select::Popup`, `Tooltip::Popup`, `Popover::Popup` |

Because `data-disabled` is omitted entirely when enabled, `[data-disabled]` and `:not([data-disabled])` selectors match reliably without needing `[data-disabled="true"]`.

## CSS Custom Properties

Floating and disclosure primitives expose measured geometry variables using short unprefixed names (`--transform-origin`, `--available-width`, `--available-height`, `--anchor-width`, `--anchor-height`) alongside primitive-scoped `--monoxus-*` and legacy `--radix-*` compatibility namespaces:

- **Transform origin**: `--transform-origin`, `--monoxus-<primitive>-transform-origin-x`, `--monoxus-<primitive>-transform-origin-y`, and `--radix-<primitive>-content-transform-origin`
- **Available space**: `--available-width`, `--available-height`, `--monoxus-<primitive>-available-width`, `--monoxus-<primitive>-available-height`, and `--radix-<primitive>-content-available-{width,height}`
- **Anchor dimensions**: `--anchor-width`, `--anchor-height`, `--monoxus-<primitive>-anchor-width`, `--monoxus-<primitive>-anchor-height`, and `--radix-<primitive>-trigger-{width,height}`
- **Content dimensions**: `--monoxus-<primitive>-content-width`, `--monoxus-<primitive>-content-height`

## Computed `z-index` Hoisting and `GlobalAttributes`

Floating overlays (`Popover::Positioner`, `Tooltip::Positioner`, `Select::Positioner`, `PreviewCard::Positioner`, and menus) render a positioned wrapper (`[data-monoxus-floating-content-wrapper]`) around your `*::Popup` surface. Monoxus automatically reads the computed `z-index` from your `*::Popup` element and hoists it onto the positioner:

- Apply stacking classes such as `z-50` directly on `*::Positioner` or `*::Popup`; you do not need to add `relative` unless an `absolute` child (such as `Tooltip::Arrow`) requires a positioned parent.
- Explicit `class`, `style`, and extra `GlobalAttributes` (such as `data-*` or `aria-*`) are merged cleanly with primitive-owned styles and attributes.

## Plain CSS Example

Target `data-state`, `data-side`, and `data-disabled` directly in your stylesheet:

```css
.tabs-trigger {
  padding: 0.5rem 0.75rem;
  border-bottom: 2px solid transparent;
  color: var(--muted-fg);
}

.tabs-trigger[data-state="active"] {
  border-bottom-color: var(--accent);
  color: var(--fg);
}

.tabs-trigger[data-disabled] {
  opacity: 0.45;
  cursor: not-allowed;
}

.select-content {
  max-height: var(--monoxus-select-available-height);
  transform-origin: var(--radix-select-content-transform-origin);
}
```

## Tailwind CSS v4 Example

Use Tailwind's `data-[...]:` variants directly in your RSX `class` prop:

```rust
use dioxus::prelude::*;
use monoxus::Tabs;

#[component]
pub fn StyledTabs() -> Element {
    rsx! {
        Tabs { default_value: "general",
            Tabs::List { class: "inline-flex gap-1 rounded-lg bg-zinc-100 p-1 dark:bg-zinc-900",
                Tabs::Tab {
                    value: "general",
                    class: "rounded-md px-3 py-1.5 text-sm font-medium text-zinc-600 data-[state=active]:bg-white data-[state=active]:text-zinc-950 data-[disabled]:opacity-50",
                    "General"
                }
                Tabs::Tab {
                    value: "security",
                    class: "rounded-md px-3 py-1.5 text-sm font-medium text-zinc-600 data-[state=active]:bg-white data-[state=active]:text-zinc-950 data-[disabled]:opacity-50",
                    "Security"
                }
            }
            Tabs::Panel { value: "general", class: "mt-3 text-sm",
                "General account settings."
            }
            Tabs::Panel { value: "security", class: "mt-3 text-sm",
                "Password and two-factor authentication."
            }
        }
    }
}
```
