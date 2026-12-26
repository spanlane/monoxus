# `monoxus/site` Storybooxus Authoring Conventions (SSoT)

Single source of truth for authoring, organizing, and verifying interactive Storybooxus stories in `ui/monoxus/site/src/stories/`. Enforced mechanically by `tests/story_verify_test/`.

For public PascalCase namespace API purity (`monoxus::<Component>`), API schema rules, and `iconoxus::lucide` icon rules, see [`DOCS_CONVENTIONS.md`](./DOCS_CONVENTIONS.md).

## 1. Standalone CSF Story Structure & Presentation

- **Standalone single-source stories only**: Author every story as an independent `TypedStory::from_view(meta, initial_state, story_rsx! { ... })` erased to `ErasedStory` with `substories: &[]`, empty `presets` (`[]`), and empty `fixtures` (`[]`).
- **Presentation & stage**: Attach `story_presentation()` (`PresentationSpec::new()`, defaulting to `ViewportPreset::Responsive`) and wrap stage content in `#[story(unwrap)] div { class: STAGE_CLASS, ... }` (`src/stories/mod.rs`).
- **Semantic theme tokens**: Style stage elements with semantic Tailwind tokens (`bg-background`, `bg-background-alt`, `text-foreground`, `border-border-card`, `bg-dark`, `bg-muted`, `border-destructive`) so every story works across Light and Dark themes.
- **Canonical Base UI parts**: Prefer canonical Base UI primitives and props (e.g., `Drawer::Provider`, `Drawer::IndentBackground`, `Drawer::Indent`, plain nested `Drawer`, `snap_point`) over legacy compat props (`active_snap_point`, `should_scale_background`).
- **Frozen GPU parity manifest**: `tests/fixtures/pilot_parity_manifest.json` is shared across dual-host DOM and GPU parity suites (updated in lockstep with GPU pilot stories when public part surfaces change; do not modify during routine DOM story additions).

## 2. Catalog Ordering, Slugs & Category

- **Single category**: Every story sets `category: STORY_CATEGORY` (`"Components"`, exported from `src/stories/shared.rs`).
- **Canonical catalog API (`src/stories/mod.rs`)**: Export `all_stories()`, `story_catalog()`, `find_story(slug)`, and `stories_for_component(component_name)`. Site pages (`pages/storybooxus.rs`, `pages/preview.rs`, `pages/component_doc.rs`) consume these helpers so `/docs/components/<slug>` Hero + `## Examples` (`StoryPreviewCard`) and `/storybooxus/<slug>*` share a single story source.
- **Exact `component_name` mapping**: `component_name` MUST match `ComponentDoc.title` verbatim; multi-word titles (e.g., `"Alert Dialog"`, `"Radio Group"`) map to their URL/snippet slug via `.to_ascii_lowercase().replace(' ', "-")` (e.g., `"alert-dialog"`, `"radio-group"`).
- **Lexicographical ordering**: Order `all_stories()` strictly lexicographically by `component_name` (A–Z, e.g., `Button` -> `Drawer` -> `Select`).
- **Default-first per component**: Within each component group:
  - The first story must have `title: "Default"` and `slug == component_slug` (e.g., `"button"`, `"drawer"`, `"select"`).
  - Every additional variant story must use the slug prefix `"{component_slug}-<variant>"` (e.g., `"button-async"`, `"drawer-detached"`, `"select-scrollable"`).
  - Variant story titles must be feature-based sentence-case labels matching upstream Base UI `page.mdx` headings (e.g., `"Detached triggers"`, `"Indent effect"`, `"Nested drawers"`, `"Non-modal"`, `"Snap points"`, `"Swipe to open"`, `"Virtual keyboard aware"`).

## 3. 4-Bucket Exhaustive Observable-Surface Coverage Contract

Every `Part` and `Prop` documented in `monoxus_site::api_schema::find_component_doc(slug)` for a Storybooxus-covered component must be accounted for in exactly one of four mechanically verified buckets in `tests/story_verify_test/`:

1. **`Control`**: Props producing an observable visual or behavioral change, exposed via `#[derive(StoryControls)]` and verified directly against `story.control_specs()`.
   - Group every control under one of five canonical panel categories:
     - `Content`: Visible text labels, titles, and placeholders (use `binding = "children"` when rendered as child text).
     - `State`: Interactive state flags (`disabled`, `pending`, `invalid`, `swipe_disabled`, `trigger_disabled`, `close_disabled`).
     - `Behavior`: Interaction policies (`modal`, `allow_deselect`, `loop_selection`, `focusable_when_disabled`, `handle_interactive`, `snap_to_sequential_points`, `modal_above`).
     - `Positioning`: Edge, placement, sizing, and offset controls (`direction`, `swipe_direction`, `position`, `side`, `align`, `same_width`, `side_offset`, `align_offset`, `arrow_width`, `arrow_height`).
     - `Dismissal`: Escape and outside-pointer dismissal policies (`dismissible`, `disable_pointer_dismissal`, `escape_key_down_behavior`, `interact_outside_behavior`).
   - **Distinct non-colliding control field names**: Never set duplicate `prop = "disabled"` (or any colliding prop key) across controls. Use distinct field names (e.g., `trigger_disabled`, `close_disabled`, `swipe_disabled`, `handle_interactive`, `arrow_width`, `arrow_height`) and map each field to its `(Part, prop)` pair in `tests/story_verify_test/`.
2. **`StoryProp`**: Structural or variant props demonstrated directly in story RSX/source (e.g., `Button::href`, `Button::on_action`, `SelectRoot::mode`, `SelectItem::{value, text, disabled}`, `DrawerRoot::{snap_points, default_snap_point, handle}`, `DrawerTrigger::{handle, payload}`), verified against generated RSX or story source.
3. **`WiredRuntime`**: Primary interactive callbacks wired to `with_state_inspector` + `with_runtime_reset` (e.g., `Button::on_press`, `DrawerRoot::{on_open_change, on_snap_point_change}`, `SelectRoot::{on_open_change, on_value_change, on_values_change}`), verified against story source and live `StoryContext::inspect_state()` / remount-reset assertions.
4. **`Excluded`**: Parts and props intentionally omitted from Storybooxus controls, categorized under the closed `ExclusionReason` taxonomy:
   - `InteractiveState`: Controlled/initial state props live-driven on stage (`open`, `default_open`, `value`, `default_value`, `values`, `default_values`, `snap_point`, `trigger_id`, `default_trigger_id`).
   - `EventCallback`: Secondary, preventable, or lifecycle callbacks not individually mirrored in State Inspector (`on_click`, `on_key_down`, `on_*_change_details`, `on_open_change_complete`, `on_dismiss_attempt`, `on_focus_out`, `on_pointer_down_outside`, `on_escape_key_down`, `on_close_auto_focus`, `on_highlight`, `on_unhighlight`).
   - `FormPlumbing`: Form submission and hidden-input plumbing (`r#type`, `name`, `form`, `autocomplete`, `required`, `read_only`, `reset_epoch`, `focus_target_id`, `SelectHiddenInput`).
   - `DomOrPortalPlumbing`: Portal host/lifecycle, DOM-ID, or render-prop wiring (`host`, `container`, `Portal::disabled`, `force_mount`, `keep_mounted`, `force_render`, `custom_anchor`, `collision_boundary`, `position_method`, `aria_labelledby`, `aria_describedby`, `items`, `child`).
   - `BoundaryCollisionTuning`: Viewport-edge collision, scroll-lock, drag physics, or focus-policy parameters requiring scroll-overflow or boundary harnesses (`avoid_collisions`, `collision_padding`, `arrow_padding`, `sticky`, `hide_when_detached`, `prevent_scroll`, `prevent_overflow_text_selection`, `physics`, `initial_focus`, `final_focus`).
   - `PartLevelOverride`: Sub-part overrides duplicating root controls already exposed (`SelectTrigger::{disabled, invalid}`).
   - `ScreenReaderOnly`: Non-visual live-region announcements (`pending_announcement`).
   - `GlobalPresentation`: Reading direction (`dir`).
   - `CompatAlias`: Legacy/compat parts and props superseded by canonical Base UI API (`DrawerRoot::{should_scale_background, active_snap_point, nested}`).

## 4. Shared Choice Helpers (`src/stories/shared.rs`)

- Place cross-component constants and `StoryChoice` enums in `src/stories/shared.rs`:
  - `STORY_CATEGORY` (`"Components"`)
  - `SideChoice` (`Bottom | Top | Left | Right`, with `to_placement_side` and `rsx_expr`)
  - `AlignChoice` (`Start | Center | End`, with `to_placement_align` and `rsx_expr`)
  - `DismissBehaviorChoice` (`Close | DeferOtherwiseClose | DeferOtherwiseIgnore | Ignore`, with `to_dismiss_behavior` and `rsx_expr`)
- **Consume-before-adding**: Add a helper to `shared.rs` only when at least one registered story consumes it.
- **No foundation `Orientation` overrides**: When an orientation-bearing component is onboarded, always map choices to `<Component>::Orientation` rather than introducing `monoxus::foundation::shared::Orientation` overrides (per `DOCS_CONVENTIONS.md` Section 4).

## 5. Single-Source `story_rsx!` Codegen & Preamble Contract

- **Single source of truth (`storybooxus::story_rsx!`)**: Author every story's live stage RSX and headless Code-panel snippet once inside `story_rsx! { state: |state: &State, ctx| imports: [...], setup: { ... }, preamble: { ... }, stage_setup: { ... }, rsx: { ... } }`, passed to `TypedStory::from_view(...)`. Never author parallel hand-written `*_rsx` `RsxNode` builders.
- **Dual Headless + Styled codegen**: `story_rsx!` emits both `render_codegen` (`Headless`, `styled: false` default — strips `class`, `style`, and `key`) and `render_styled_codegen` (`Styled`, `styled: true` — emits resolved `class`/`style` literals while still stripping `key`, `#[story(stage)]`, and `#[story(unwrap)]`). Both Storybooxus `CodePanel` and `/docs` `StoryPreviewCard` default to `Headless` (`styled: false`) and expose a compact `Styled` switch (`role="switch"`). Put all pure styling/class locals in `setup:` (so `styled_codegen` resolves them to literal strings) and keep only `ctx`/hook plumbing in `stage_setup:`.
- **Presentation-only `class`/`style`**: Never rely on `class: "sr-only"` for accessible names; use `"aria-label": "..."` or `VisuallyHidden` so toggling `Headless` preserves full accessibility. Semantic WAI-ARIA attributes (`"aria-hidden": "true"`, `"aria-label": "..."`) are retained in both codegen modes.
- **Explicit `#[story(...)]` annotations**:
  - Elements: `#[story(unwrap)]` removes layout-only wrapper tags (`div { class: STAGE_CLASS, ... }`, flex/spacing containers) and splices children directly into the parent; `#[story(stage)]` omits stage-only elements (readout boxes, stage instructions, `sr-only` spans) from codegen.
  - Props: `#[story(stage)]` omits workbench-only callbacks, deterministic clock pins (`today:`), and plumbing (`on_press`, `on_open_change`, `items`, `snap_point`); `#[story(eval)]` evaluates constants/loop bindings via `ToRsxExpr`; `#[story(default = <expr>)]` elides props equal to their library default via `RsxDefaultEq` (including typed `{:?}` `f32` decimals like `6.0` — use `#[story(default = <T>)] prop: state.field` directly on scalar `Option<T>` controls rather than `#[story(default_if = ..., code = format!("Some({})", ...))]`); `#[story(code = <expr>)]` and `#[story(default_if = <bool_expr>, code = <expr>)]` handle custom user-facing snippets (e.g., bare async closures for `Button.on_action` without workbench telemetry) and `StoryChoice` enum formatting. Always pass bare values and bare closures (`|v| ...`, `|_| async { ... }`) — never wrap single-`Option<T>` props in `Some(...)` / `Option::from(...)` / `DateValue::Date(...)` / `TimeValue::Time(...)` or closures in `Callback::new(...)` / `EventHandler::new(...)` / `Button::AsyncAction::new(...)`.
- **Automatic conditional & grouped imports (zero `monoxus::foundation::*` in user snippets)**: Declare candidate public imports in `imports: [...]` grouped by module prefix (`"use monoxus::{AlertDialog, Menu};"`, `"use iconoxus::lucide::{Check, ChevronDown, ChevronUp, ChevronsUpDown};"`) using component-owned namespace re-exports (e.g. `Dialog::DismissBehavior`, `Dialog::Payload`, `Calendar::Date`, `DateRangeField::DateValueRange`) — never import `monoxus::foundation::*` in `imports: [...]`, `snippets/*.rs`, or rendered codegen (top-of-file Rust `use` statements used solely by stage helpers remain allowed). Never repeat duplicate-prefix `use` lines. `storycore::render_rsx_snippet` scans non-string/non-comment root-scope identifiers in the rendered preamble + `rsx!` body and emits only referenced imports in declaration order.
- **`for`-loop preservation & self-contained `preamble:`**: `story_rsx!` preserves `for <pat> in <iter> { ... }` in both Headless and Styled codegen by default (use `#[story(unroll)]` only when explicit unrolling is required). Any non-range collection iterated in a codegen-emitted `for` loop MUST be declared inside `preamble: { ... }` (via `const` or `let`, preferring value-iterating arrays `[(&str, &str); N]`) so the copied snippet is 100% self-contained and compiles under `rustc`. Prefer `for` loops over 5+ copy-pasted identical sibling elements (e.g., form field lists).
- **Brand-free user-facing copy**: Story titles, descriptions, control labels/defaults, visible RSX copy, and generated snippets must refer to `Monoxus` or neutral technical terminology — never `"Base UI"`, `"Radix"`, or `"Bits UI"` (internal `///` doc comments remain allowed).
- **Minimal default-elided output**: Storybooxus's Code panel always renders minimal RSX with library-default props omitted (`include_defaults = false`; no `Include Defaults` toggle in the UI), while `StoryView::render_codegen(&state, true)` preserves full output for `parity_manifest` compatibility.
- **Preamble contract & single-use hygiene**: Put only hooks (`use_signal`, `use_memo`, `<Component>::use_handle`), `const` loop tables, derived values, or multi-use bindings needed by copied user code in `preamble: { ... }`; inline single-use non-hook `let` bindings directly into RSX props (unless annotated `// [ALLOW-PREAMBLE-LET]`) and omit redundant `default_placeholder:` when `default_value:`/`value:` already seeds the initial date/month. `story_rsx!` runs `preamble` on the live stage, tracks its `let`-bound identifiers as symbolic locals so interpolations like `"{active_payload}"` stay intact, and emits:
  1. Referenced import lines
  2. Blank line
  3. Formatted preamble statement(s)
  4. Blank line
  5. `rsx! { ... }`
- **`rustc` golden verification**: Every story's generated RSX (evaluated via `StoryContext::render_codegen`) must compile under `rustc` via the `golden!` macro (or a direct `fn() -> Element` + `stringify!` block when a `preamble` local is interpolated inside a string literal like `"{active_payload}"`) in `tests/story_verify_test/`.

## 6. State Inspector, Runtime Reset & Opt-In Scenarios

- **Mandatory on stateful interactive stories**: Attach both `with_state_inspector` (reporting live uncontrolled runtime state such as `open`, `value`, `values`, `snap_point`, `active_payload`, `clicks`, `completed`) and `with_runtime_reset` (resetting runtime mirrors without mutating control values). When synchronizing reactive hook state in `stage_setup`, use event callbacks or a guarded `use_effect` (checking a `Signal` via `.peek()` before calling `ctx.update_state(...)`, since `StoryContext::render_with_theme` holds an immutable instance borrow during render).
- **Opt-in actions & scenarios**: Use `with_action` and `with_scenarios` selectively where deterministic action-level smoke checks add value (e.g., `button`'s `press` action and `click-logs-press` scenario).

## 7. Base UI Visual Fidelity, Static Guards, Engine Audit & Live QA

- **Upstream Base UI 1:1 Demo Parity (Wave 2+ Mandatory Rule)**:
  - Wave 2+ components MUST match upstream `ui/reference/base-ui/docs/src/app/(docs)/react/components/<slug>/demos/` 1:1 in story inventory, initial prop defaults, and interactive demo structure — never invent synthetic extra stories not present in upstream `demos/`.
  - Sub-parts absent from upstream demos (e.g., `Toolbar::Input`, `Menu::LinkItem`, `Select::Backdrop`) MUST be recorded in `excluded_parts` (`PartLevelOverride`) — and any unrendered sub-part props in `excluded_props` (`PartLevelOverride` / `EventCallback`) — in `tests/story_verify_test/` rather than fabricating extra stories.
- **Base UI 1:1 demo checklist**:
  - Use sentence-case feature-based titles matching upstream Base UI `page.mdx` headings.
  - Use theme-aware backdrop opacity (`[--backdrop-opacity:0.2] dark:[--backdrop-opacity:0.7]`) and `Viewport::after` dark-aware bottom bleed masks for bottom, snap-point, and virtual-keyboard sheets.
  - Enforce the single-padding stage rule (`StoryPreviewCard` `p-0` + `STAGE_CLASS` `p-6`); omit extraneous competing triggers or stray `X` close chrome not present in the Base UI reference demo.
  - Wire accessible form controls properly (`r#for` + `id` label linkage or wrapped control; `initial_value:` for uncontrolled `input`/`textarea` elements instead of static `value:` without `oninput`).
- **Static CSS, Form, Codegen & Copy Anti-Pattern Guards**: `tests/story_verify_test/` scans every `src/stories/*.rs` file (and all registered stories) to reject:
  1. Tailwind v4 standalone `translate-[xy]-` / `data-[starting|ending-style]:*translate-` mixed with `[transform:...]` or `transition-[...transform...]` (without `translate` listed).
  2. `active:scale-*` combined with `transition-colors` (non-transitioned press-scale).
  3. Uncontrolled raw `input {` / `textarea {` blocks setting `value:` without `oninput`, `readonly`, or `disabled`.
  4. Raw `label {` blocks lacking `r#for:` and lacking a wrapped interactive control.
  5. Duplicate-prefix `use` lines in `imports: [...]` or rendered Headless/Styled snippets.
  6. Unrolled `for` loops in loop-backed stories (`select`, `combobox`, `scroll-area-both`, `dialog-outside-scroll`, `dialog-inside-scroll`, `drawer-virtual-keyboard`) or non-self-contained loop iterators.
  7. External brand copy (`"Base UI"`, `"Radix"`, `"Bits UI"`) in story metadata, control specs, or generated snippets.
  8. `cursor-not-allowed` tokens in `src/stories/**` without an explicit disabled-state modifier prefix (`disabled:`, `data-[disabled]:`, `aria-disabled:`, `[&:disabled]:`, `group-disabled:`, `group-data-[disabled]:`, `peer-disabled:`, `peer-data-[disabled]:`).
  9. **Guard 9 (No cascading state-control shadowing)**: Within any `story_rsx!` block that binds a cascading state control (`required`, `disabled`, `read_only`, `invalid`) to `state.*`, never hardcode `<prop>: true` / `Some(true)` on a descendant part unless explicitly annotated `// [ALLOW-INDEPENDENT-STATE-PROP]`.
  10. **Guard 10 (No unnecessary `Some(...)` / value-wrapper props, closure wrappers, or public `today:`)**: Across `src/stories/**/*.rs`, `src/stories/snippets/*.rs`, `src/pages/**/*.rs`, and rendered Headless/Styled codegen for all registered stories, reject unnecessary `<prop>: Some(...)` on RSX component props (outside `Option<Option<T>>` allowlists, `Some(None)`, and explicit `// [ALLOW-SOME-PROP]`), `Some(...)` story codegen generators (`fn rsx_some`, `format!("Some(`, `default = Some(`), `Option::from(` / `DateValue::Date(` / `TimeValue::Time(` wrappers across stories/snippets/codegen, `Callback::new(` / `EventHandler::new(` / `Button::AsyncAction::new(`, and non-stage `today:` props in rendered Headless/Styled codegen (unless annotated `// [ALLOW-PUBLIC-TODAY]`).
  11. **Guard 11 (Orientation-layout adaptation)**: Every story file under `src/stories/**/*.rs` (excluding `snippets/`) declaring an `orientation` control (`pub orientation:` inside a `#[derive(... StoryControls ...)]` struct) must adapt its container or part layout via `data-[orientation=...]` styling utilities or `story_rsx!` `setup:` `state.orientation` class branching (never forwarding `orientation: state.orientation` alone without visible layout adaptation).
  12. **Guard 12 (Codegen liveness, hygiene & `state.`/`ctx.` leak guard — `static_guards/codegen_liveness_guard.rs`)**: Parses rendered Headless and Styled codegen (`render_codegen(None, false)` and `render_styled_codegen(None, false)`) across all registered stories via `syn` to reject unused `let`/`const` bindings, unused `let mut` qualifiers, unused non-`_` `for` loop bindings, `state.`/`ctx.` leakage in codegen, non-control `StoryControls` fields inside non-`#[story(stage)]` `if`/text blocks, and non-hook/non-`const`/non-derived single-use `preamble` `let` bindings (`// [ALLOW-PREAMBLE-LET]` opt-out).
  13. **Guard 13 (No `monoxus::foundation::*` in user-facing story snippets — `static_guards/codegen_copy_guards.rs`)**: Scans `imports: [...]` blocks in `src/stories/**/*.rs` (excluding top-of-file Rust `use` lines used solely by stage helpers), `src/stories/snippets/*.rs`, and rendered Headless/Styled codegen across all registered stories to reject any `monoxus::foundation::` reference (0 occurrences).
- **Runtime Control-Effectiveness Guard (`runtime_state/control_effectiveness.rs`)**: Every boolean (`ControlKind::Toggle`) control across all registered stories is toggled `false` vs. `true` via `StoryContext` and must produce an observable diff in SSR HTML or Headless codegen; toggling `required=false` must not leave `required="true"`, `aria-required="true"`, or `data-required=""` in SSR HTML.
- **Cross-Component Engine Measurement & Web Style Audit (Step 3 checklist for measurement/overlay primitives)**:
  1. Synchronize `offset_rect()` with `ResizeObserver` without async window-resize clobbers.
  2. Reset cached open-state extent/metrics cleanly on close so re-open starts from a known baseline.
  3. Never overwrite layout extent with a post-transform `get_client_rect().await` read during an active transition.
  4. Keep `visual_metrics()` reads reactive so geometry updates propagate without stale snapshots.
  5. **Web Inline-Style Retention Trap (`DioxusLabs/dioxus#5810`)**: Never conditionally emit and later drop inline CSS declarations (such as `transition: none;` or `width: max-content;`) on Web overlays/Positioners — `dioxus-interpreter-js` retains dropped inline properties on the DOM element. Toggle `data-*` attributes (e.g. `data-instant="measuring"`) or use `FloatingHandle::wrapper_style_adaptive(...)` instead.
  6. **Overlay Focus-Return Invariants**: Always guard closing-popup hover-highlight paths on `open`, clear `highlighted_id` on close, rely on `FocusReturnMode::Later` (`FocusScopeHandle::apply_close_focus`) for Web/GPU pointer dismisses, include owning anchor triggers/inputs in `modal_keep_ids` + `pointer-events: auto;` for anchored modal overlays, and suppress close auto-focus on hover-leave closes.
  7. **Hover-Open & Trigger-Click Parity Invariants**:
     - **Narrower-element stall-free `safePolygon` trough**: Axis-aligned trigger-to-popup hover corridors use the narrower element's cross-axis bounds with 1px main-axis seam tolerance (`ui-sdk` `axis_aligned_trough`), skip `< 0.1 px/ms` velocity checks on the initial leave sample (`!is_leave`), and cancel/suppress stall timers while the pointer rests in the trough or over `from_rect`, closing immediately when moving to the opposite side or outside the trough after landing.
     - **`500ms` `PATIENT_CLICK_THRESHOLD` `stick_if_open` promotion**: Clicking an already hover-opened trigger within `< 500ms` promotes the overlay (`Menu`, `Popover`, `NavigationMenu`) to click-owned open state so it stays open across pointer leave until dismissed by a second click or outside/Escape dismiss; clicking after `>= 500ms` (patient click) toggles the overlay closed.
     - **`PreviewCard` trigger click preservation**: Clicking a hover-opened `PreviewCard` trigger keeps the card open (`effective_trigger_id` and registered trigger IDs stay inside `dismiss_boundaries` across DOM and GPU `sync_branches`), while `pointerdown` before `open_delay`, outside clicks, and post-click `pointerleave` continue to dismiss normally.
     - **Permanent `qa_stories.mjs` behavioral probes**: Enforce these invariants live via `enabled-control-cursor` (every story: no enabled interactive control computes `cursor: not-allowed`), `nested-submenu-hover` (`navigation-menu-nested`: teleported `offsetParent` outside outer viewport, zero right-edge clipping, zero post-transition width snap, real-pointer transit stays open across `300ms`, blank-space leave closes both), `hover-gap-bridge` (off-arrow trigger-to-popup gap pause `600ms` stays open, opposite-side exit closes), `hover-click-stick` (`<= 25ms` open poll -> `< 500ms` click sticks & survives `(5,5)` leave -> 2nd click closes; reset -> `>= 500ms` patient click closes), and `preview-card-trigger-click` (temporary `preventDefault()` guard on `<a target="_blank">` trigger click stays open -> pointer leave closes).
  8. **Dual-Host Core SSoT Placement**: Place pure `#![no_std]` logic in `ui/ui-sdk`, host-neutral Dioxus Signal/Hook/overlay orchestration (timers, corridors, focus-return, branch/escape registries, dismiss layers, presence) in `ui/monoxus/crates/monoxus-core` over `HostHandle` capability traits (`*_with_host`), and only substrate-bound adapters in `monoxus-dom-*` or custom GPU-host crates.
- **Open-state visual occlusion & Live QA Harness (`scripts/qa_stories.mjs`)**: Before closing any UI, theme, or animation parity task, inspect live rendered Light/Dark screenshots (`read_file`) and run the reusable zero-dep QA harness (covering 30-frame `requestAnimationFrame` monotonic trajectory checks on 1st + 2nd open, dialog text/button overlap checks, scoped container occlusion checks, permanent `behavioral` probes — post-close settled disclosure `hidden="until-found"`, multi-trigger switch & animation adaptation, real-pointer `page.mouse` focus-return matrix (`item-click`, `close-btn-click`, `trigger-reclick`, `outside-click`, `escape`, `hover-leave`), hover-open & trigger-click parity (`hover-gap-bridge`, `hover-click-stick`, `preview-card-trigger-click`), docs sticky TOC, and collapsible `PropsTable` + codeblock collapse scroll-anchoring — Light/Dark screenshots, and `gui-diff compare`):
  - `node scripts/qa_stories.mjs --component <slug> --base-url http://127.0.0.1:8080 --gui-diff-ref <url> --gui-diff-target "<heading>" --run-name <name> --modes raf,overlap,occlusion,behavioral,screenshots,gui-diff`

## 8. New Component Scaling Checklist & Verification

1. Inspect `src/api_schema/<slug>.rs` and classify every Part and Prop into the 4 coverage buckets (`Control`, `StoryProp`, `WiredRuntime`, `Excluded`).
2. Reuse helpers from `src/stories/shared.rs` (adding new shared helpers only when consumed).
3. Author `src/stories/<slug>_story.rs` with a `"Default"` story (`slug == "<slug>"`) plus any needed variant stories (`slug == "<slug>-<variant>"`), using `TypedStory::from_view(..., story_rsx! { ... })` and `with_state_inspector` + `with_runtime_reset` for stateful stories.
4. Register the module and stories in `src/stories/mod.rs` in strict lexicographical `component_name` order (`component_name == ComponentDoc.title`) with `"Default"` first, and generate `src/stories/snippets/<slug>.rs` via `UPDATE_STORY_SNIPPETS=1 cargo test --features server --test story_verify_test`.
5. Add the component's 4-bucket coverage table, `StoryContext`-backed `golden!` compile checks, and runtime inspector/reset assertions to `tests/story_verify_test/`.
6. Run verification from `ui/monoxus/site`:
   - `run-queue --slot cargo -- cargo test --features server --test story_verify_test`
   - `run-queue --slot cargo -- cargo test --features server`
   - `run-queue --slot cargo -- cargo check --target wasm32-unknown-unknown --features web`
   - `run-queue --slot cargo -- cargo clippy --all-targets --features server -- -D warnings`
   - `node --test scripts/qa_stories.test.mjs && node scripts/qa_stories.mjs --component <slug> --base-url http://127.0.0.1:8080`
7. **Wave Closure Hygiene**: Run `dep-graph` drift checks on any local `[patch.crates-io]` overrides and record the verified clean SHA via `release-gate.sh --record` before closing the wave.
