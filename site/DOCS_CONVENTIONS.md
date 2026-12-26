# `monoxus/site` Documentation & Authoring Conventions (SSoT)

Single source of truth for authoring and maintaining `monoxus/site` API schemas, `Anatomy` blueprints, interactive demos, Storybooxus stories, and Markdown guides. Enforced automatically where possible by `tests/api_drift_test.rs`.

## 1. Public PascalCase Namespace API Purity

`../src/namespaces.rs` is the sole public API surface of `monoxus`. All user-facing documentation (`src/api_schema/*.rs`, `src/api_schema/types_ref.rs`, `content/**/*.md`, `src/stories/*.rs`, `../README.md`) must follow these rules:

- **Public types & functions only**: Never expose hidden internal aliases (e.g., `ButtonType`, `AsyncButtonAction`, `AccordionMode`, `DialogMode`, `DrawerSnapPoint`, `ToastManager`, `create_toast_manager`, `use_toast_manager`). Use the owning public namespace path (`Button::Type`, `Button::AsyncAction`, `Accordion::Mode`, `Dialog::Mode`, `Drawer::SnapPoint`, `Toast::Manager`, `Toast::create_manager`, `Toast::use_manager`).
- **Component-owned aliases over `foundation::*`**: When a component namespace exports its own alias of a shared/foundation type (`Side`, `Align`, `Orientation`, `Direction`, `CheckedState`), use `<Component>::<Alias>` (e.g., `Popover::Side`, `ScrollArea::Orientation`, `Checkbox::CheckedState`) in that component's schema, anatomy, and demos.
  - Shared multi-component schemas (`src/api_schema/shared_menu.rs` serving `Menu`, `ContextMenu`, and `Menubar`) may use bare shared type names (`PlacementSide`, `PlacementAlign`, `PortalHost`, `CheckedState`).
  - Verify exact underlying types before aliasing (e.g., `Toast::Viewport.dir` uses foundation `Direction` `Ltr | Rtl`, not `Toast::Direction` `Auto | Ltr | Rtl`; `Switch` uses `bool`, not `CheckedState`).
- **Public part names in prose**: Always write compound parts as `<Component>::<Part>` (e.g., `Dialog::Trigger`, `Dialog::Portal`, `Tabs::List`, `Field::Control`, `Agent::Provider`) and root components as `<Component>` (never `DialogRoot`, `ButtonRoot`, `TabsRoot`, `SwitchRoot`, `AsChildSlot`, or `"also aliased as ..."`).
- **Internal `PartDoc.name` exception**: `PartDoc.name` is an internal source-matching key matched against `#[component] pub fn` in `../crates/monoxus-dom-*` by `tests/api_drift_test.rs` and translated to public headings by `part_display_name()`. Keep `PartDoc.name` aligned with the component function name, never expose internal `PartDoc.name` strings in descriptions.
- **Neutral user-facing prose**: Never mention external library brand names (`"Base UI"`, `"Bits UI"`, `"Radix"`) in user-facing prose (`ComponentDoc.{description, anatomy, keywords}`, `PartDoc.description`, `PropDoc.description`, `DataAttrDoc.description`, `CssVarDoc.description`, `KeyboardDoc.description`, or `CSS_TOKENS_SNIPPET`). Only literal runtime identifiers actually emitted by `monoxus` (`--radix-*`, `data-radix-*`) are permitted, described neutrally (e.g., `"Compatibility alias for ..."`). Enforced by `api_drift_test.rs`.

## 2. API Schema (`src/api_schema/<slug>.rs`) & `types_ref.rs`

- **Source fidelity**: Verify every part, prop, default, `data-*` attribute, CSS custom property, and keyboard interaction directly against `../crates/monoxus-dom-*` and `../../ui-sdk`. Never invent unsupported props, attributes, or key bindings.
- **Types & defaults**:
  - `type_simple`: strip outer `Option<...>` and use the public namespace type (e.g., `Button::Type`, `Popover::Side`, `bool`, or `Option<String>` for `Option<Option<String>>`). Keep `src/api_schema/*.rs` AST-exact against `monoxus` (`Option<Callback<...>>` / `Option<EventHandler<...>>`) so `api_drift_test.rs` and `lookup_type_definition` remain exact.
  - `type_full`: exact public Rust type signature (e.g., `Option<monoxus::Button::AsyncAction>`, `monoxus::Button::Type (Button | Submit | Reset)`).
  - **Render-time `PropsTable` & Markdown formatting (`format_collapsed_type` / `format_expanded_type`)**:
    - **Closure props**: Render uniformly as Rust `FnMut(...)` trait signatures in both collapsed and expanded views (never raw `EventHandler<...>`, `Callback<...>`, `Option<Callback/EventHandler>`, or `Option<FnMut(...)>`): `EventHandler<T>` / `Option<EventHandler<T>>` → `FnMut(T)` (including `FnMut(())` and tuple `FnMut((A, B))`); `Callback<Args, ()>` / single-arg `Callback<Args>` → `FnMut(Args)`; `Callback<Args, Ret>` (`Ret != ()`) → `FnMut(Args) -> Ret` (preserving double parens for tuple args such as `FnMut((f64, f64)) -> String`); `Command::FilterCallback` → `FnMut((String, String, Vec<String>)) -> f64`; `Button::AsyncAction` (`Button.on_action`) → `FnMut(MouseEvent) -> Future | FnMut() -> Future` (collapsed) and `FnMut(MouseEvent) -> impl Future<Output = ()> | FnMut() -> impl Future<Output = ()>` (expanded). Enforced across all 48 schemas by `api_drift_test.rs`.
    - **Non-closure value `Option<T>` props**: Collapsed displays `prop.type_simple` unchanged; expanded formats via `format_expanded_type` as `T | Option<T>` (preserving any trailing variant list `(A | B)` once at the end) with no extra `Optional` badge or prose footnote.
  - `default`: write enum defaults with the public namespace path (e.g., `Button::Type::Button`, `Accordion::Mode::Single { collapsible: false }`).
  - Preserve raw identifiers (`r#type`, `r#for`).
  - Omit pure universal boilerplate props (`class`, `style`, `attributes`, `on_mounted`, `agent`, `children`, standard `child: Callback<Vec<Attribute>, Element>`) from `PartDoc.props` — these are covered by the shared Common Props footer and enforced by `api_drift_test.rs`.
- **Type-definition popovers (`src/api_schema/types_ref.rs`)**:
  - Register every component-namespaced type under its qualified `"<Component>::<Type>"` key (e.g., `"Button::Type"`, `"Accordion::Orientation"`, `"Popover::Side"`) and format definition headers with the public path (`// monoxus::Button::Type\npub enum Type { ... }`).
  - Keep distinct enum defaults exact against `ui-sdk` (e.g., `Accordion::Orientation` defaults to `Vertical`; `Separator::Orientation` has no `Both`; `Field::Orientation` has `Vertical | Horizontal | Responsive`; `Drawer::Direction` is `Bottom | Top | Left | Right`; `Drawer::SwipeDirection` is `Down | Up | Left | Right`; `Toast::Direction` is `Auto | Ltr | Rtl`).
  - Bare-ident fallback in `lookup_in_type_expr` applies only to unqualified tokens or `foundation::`-qualified paths — never strip an unknown `<Component>::` prefix to match an unrelated foundation enum.
- **Header links**: `DocPageHeader` shows `Copy Page`, `View Source`, and `Try in Storybooxus` (when registered). Do not add Radix-style `WAI-ARIA * Pattern` pills or `aria_url`/`aria_label` fields to `ComponentDoc` (aligning with Base UI & Bits UI); document keyboard semantics in the `Keyboard Interactions` table instead.
- **Keyboard interactions**: Document only library-implemented keyboard behaviors (roving focus, focus trap, Escape dismissal, typeahead, arrow navigation, etc.); omit native browser defaults unless the primitive overrides or suppresses them (e.g., disabled/pending `Button` Enter/Space suppression). Enforced by `tests/api_drift_test.rs`:
  - **Exhaustive coverage & 9-slug non-interactive allowlist**: Every component schema must define a non-empty `keyboard` table except the explicit 9 non-interactive components (`accessible-icon`, `aspect-ratio`, `avatar`, `field`, `label`, `meter`, `progress`, `separator`, `visually-hidden`), which must keep `keyboard: &[]`.
  - **Canonical key spelling**:
    - Use full WAI-ARIA / Web `KeyboardEvent.key` names (`Escape`, `ArrowUp`, `ArrowDown`, `ArrowLeft`, `ArrowRight`, `Delete`, `PageUp`, `PageDown`, `Enter`). Never use standalone shorthands (`Esc`, `Up`, `Down`, `Left`, `Right`, `Del`, `PgUp`, `PgDn`, `Return`); multi-word pointer/gesture labels such as `Right Click` remain allowed.
    - Format key chords with spaces around `+` (`Shift + Tab`, `Ctrl + V / Cmd + V`, `Shift + PageUp / PageDown`) — never unspaced `Shift+Tab`, `Ctrl+V`, or `Cmd+V`.
    - Capitalize collective arrow labels as `Arrow Keys` (never lowercase `Arrow keys`).

## 3. Pure-Structure `Anatomy` Blueprint Rules

`Anatomy` is a **strict structural-only part blueprint**, never a preset, copy sample, or feature showcase (variants, props, and interactive labels belong in Storybooxus stories, `/docs` demos, and the API Reference). Enforced across all 48 components by `anatomy_is_strictly_structural_only` in `tests/api_drift_test.rs`:

- **Import header**: Start with `use monoxus::<Component>;` (or `use monoxus::{Menu, Menubar};` for composite primitives; preserves the `hl-kw` syntax-highlighting check). Zero `monoxus::foundation::*` imports.
- **Public PascalCase parts only**: Wrap the root component in `rsx! { ... }` using exclusively valid public root exports (`<Component>`) or namespace parts (`<Component>::<Part>`) defined in `../src/namespaces.rs`.
- **Zero quoted string literals**: Never include `"..."` text labels or placeholder copy inside `rsx! { ... }` (outside `//` line comments). Every leaf part is empty braces (`Dialog::Trigger {}`, `Button {}`).
- **Zero props**: Never pass props (`value:`, `href:`, `label:`, `r#for:`, `src:`, `alt:`, `ratio:`, `count:`, `render_children:`, `child:`, etc.) inside `rsx! { ... }`.
- **Zero raw HTML elements & zero control flow**: Never include `div {}`, `span {}`, `input {}`, `svg {}`, `for`, `match`, or closures (`move |...|`). Show nested parts directly in valid parent-child containment order.
- **No duplicate consecutive sibling leaves**: Show each structural part once per parent slot (sole structural exceptions: `Resizable::Panel {}` separated by `Resizable::Handle {}`, and `Toast` stacked vs. anchored branches separated by concise `//` comments).

## 4. Interactive Demos, Storybooxus Stories & Icons

- **Icons**: Use `iconoxus::lucide::*` (`iconoxus = { version = "0.2.0", features = ["lucide"] }`). Never import `iconoxus_lucide` or `dioxus_icons`.
- **Idiomatic `monoxus`**: Prefer `Option<T>` controlled props + `on_*_change` callbacks (or uncontrolled `default_*` props). Omit manual `id` props unless a fixed DOM ID is required. Use `<Component>::Side`, `<Component>::Align`, and `<Component>::Orientation` instead of `monoxus::foundation::*` imports. Never wrap values in `Some(...)` for single-`Option<T>` props in demos, stories, pages, or snippets (`large_step: 200.0`, `delay: 600`, `open: open()`, `side: Menu::Side::Bottom`); reserve `Some(...)` exclusively for `Option<Option<T>>` controlled-nullable props (e.g., `Combobox.value`) or dynamic `Option<T>` expressions (`if cond { None } else { Some(v) }`). Always pass bare closures (`|v| ...`, `move |_| async move { ... }`) rather than `Callback::new(...)`, `EventHandler::new(...)`, or `Button::AsyncAction::new(...)`.
- **Shared providers**: `Tooltip` per-root overrides preserve shared `Tooltip::Provider` skip-delay coordination; omit overrides when defaults suffice.
- **Styling**: Use semantic Tailwind tokens (`bg-background`, `bg-background-alt`, `text-foreground`, `border-border-card`, etc.) so demos and Storybooxus stories follow light/dark themes.
- **Single-source Storybooxus-in-Docs sharing**: Story-backed docs are enabled automatically whenever `!stories_for_component(doc.title).is_empty()` in `src/pages/component_doc.rs` (no hardcoded slug list). Migrated components define all interactive showcases once in `src/stories/<slug>_story.rs`: `/docs/components/<slug>` embeds the `"Default"` story as Hero and remaining stories under `## Examples` (with TOC entries) via `StoryPreviewCard`, pairing the live interactive stage with a collapsible dual `Headless` (`styled: false` default) / `Styled` (`styled: true`, controlled via a `Styled` `monoxus::Switch`) syntax-highlighted RSX panel and a direct `Open in Storybooxus` link to `/storybooxus/<story-slug>`.
- **Canonical story snippets (`src/stories/snippets/<slug>.rs`)**: `build.rs` reads `src/stories/snippets/<slug>.rs` for `highlighted_demo(slug)` and generated `public/docs/components/{slug}.md`. `tests/story_verify_test/` enforces byte-for-byte parity against each component's Default story headless codegen; refresh after intentional story changes with `UPDATE_STORY_SNIPPETS=1 cargo test --features server --test story_verify_test`.
- **Presentation-only `class`/`style`**: Keep `class` and `style` strictly visual so toggling between `Headless` and `Styled` never changes accessibility semantics. Use `aria-label` or `VisuallyHidden` instead of `class: "sr-only"`.
- **Storybooxus stories & live QA (`src/stories/`, `scripts/qa_stories.mjs`)**: Follow [`STORYBOOXUS_CONVENTIONS.md`](./STORYBOOXUS_CONVENTIONS.md) for standalone CSF structure, Wave 2+ Base UI parity rules, static CSS/form guards, 4-bucket coverage, dual Headless/Styled `story_rsx!` codegen, and live verification via [`scripts/qa_stories.mjs`](./scripts/qa_stories.mjs).

## 5. Markdown Guides (`content/**/*.md`)

- **Overview prose**: Lead overview pages with the Web (WASM) + Blitz Native value proposition. Link project names (`[Dioxus]`, `[monoxus]`, `[ui-sdk]`, `[oxidase]`, `[Blitz]`) instead of bare backticks. Keep `Getting Started` focused on installation and a hands-on first example; place deeper state, styling, and composition topics in `content/guides/`.
- **Public API terminology**: Never mention legacy flat part names (`DialogRoot`, `DialogTrigger`, `PopoverPopup`, `TabsList`, etc.), `AgentHints`, `AgentProvider`, or `AsChildSlot` — enforced by `api_drift_test.rs`.

## 6. New Component Checklist & Verification

1. Add `src/api_schema/<slug>.rs` following Sections 1–3 and register it in `src/api_schema/mod.rs`.
2. Register any new component-scoped enums/structs in `src/api_schema/types_ref.rs` under qualified `"<Component>::<Type>"` keys.
3. Add `src/stories/<slug>_story.rs` following [`STORYBOOXUS_CONVENTIONS.md`](./STORYBOOXUS_CONVENTIONS.md) and wire it in `src/stories/mod.rs`.
4. Verify sidebar/search/markdown generation via `src/docs_data.rs` and `build.rs`.
5. Run verification from `ui/monoxus/site` (serialized via `run-queue --slot cargo`):
   - `run-queue --slot cargo -- cargo test --features server` (runs `api_drift_test`, including `part_display_names_match_monoxus_namespaces` and `docs_public_namespace_purity_and_types_ref_guards`, plus `story_verify_test`)
   - `run-queue --slot cargo -- cargo check --target wasm32-unknown-unknown --features web`
   - `run-queue --slot cargo -- cargo clippy --all-targets --features server -- -D warnings`
   - `node --test worker/redirects.test.ts` (when routes/redirects change)
   - `run-queue --slot cargo -- dx build --platform web` (or `--release` + `./scripts/check_export.sh` for static export checks)
