# `monoxus/site` Instructions

- **Authoring & Documentation Conventions (SSoT)**: Follow [`DOCS_CONVENTIONS.md`](./DOCS_CONVENTIONS.md) for `src/api_schema/`, `src/api_schema/types_ref.rs`, `Anatomy` blueprints, `src/demos/`, canonical `src/stories/snippets/`, and `content/**/*.md`, and [`STORYBOOXUS_CONVENTIONS.md`](./STORYBOOXUS_CONVENTIONS.md) for all `src/stories/` Storybooxus authoring, Wave 2+ Base UI parity rules, 4-bucket coverage, pure headless RSX codegen, and `tests/story_verify_test/` static CSS/form guards.
- **Live QA Harness**: Run `node scripts/qa_stories.mjs --component <slug>` (with optional `--gui-diff-ref` / `--modes raf,overlap,occlusion,behavioral,screenshots,gui-diff`) for live trajectory, overlap, occlusion, behavioral (disclosure, animating multi-trigger, real-pointer focus-return, sticky TOC, collapsible API table, scroll-anchored codeblock), screenshot, and `gui-diff` checks.
- **Automated Drift Guards**: `tests/api_drift_test.rs` enforces source-prop parity against `../crates/monoxus-dom-*`, namespace alignment against `../src/namespaces.rs`, `types_ref.rs` collision-free lookups, zero hidden internal aliases / legacy flat part names, and clean `content/**/*.md` terminology.
- **Canonical Verification (from `ui/monoxus/site`)**:
  - `run-queue --slot cargo -- cargo test --features server`
  - `run-queue --slot cargo -- cargo check --target wasm32-unknown-unknown --features web`
  - `run-queue --slot cargo -- cargo clippy --all-targets --features server -- -D warnings`
  - `node --test worker/redirects.test.ts` (when routes/redirects change)
  - `node --test scripts/qa_stories.test.mjs && node scripts/qa_stories.mjs --component <slug>` (live QA harness)
