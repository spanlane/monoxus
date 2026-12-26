# monoxus-site

Official documentation, API Reference, and interactive Storybooxus showcase website for [Monoxus](https://github.com/spanlane/monoxus) headless Dioxus primitives.

## Authoring Conventions

- Documentation, API schema, Anatomy, and icon rules: [`DOCS_CONVENTIONS.md`](./DOCS_CONVENTIONS.md)
- Storybooxus interactive stories, 4-bucket coverage, and `story_rsx!` single-source codegen rules: [`STORYBOOXUS_CONVENTIONS.md`](./STORYBOOXUS_CONVENTIONS.md)

## Local Development

### Prerequisites

- Rust (`wasm32-unknown-unknown` target)
- `dioxus-cli` (`0.8.0-alpha.4`)
- Node.js (for running edge worker tests)

### Repository Layout & `monoxus` Dependency

`monoxus-site` lives in `monoxus/site/` as an excluded independent Cargo package. `site/Cargo.toml` consumes the parent crate directly via `monoxus = { path = ".." }`, keeping local builds and CI aligned with core fixes.

Run all site commands from the `site/` directory.

### Run Dev Server

```sh
dx serve --platform web
```

### Run on Native (Blitz Desktop)

```sh
cd site && cargo run --features native
```

Under `--features native`, Tailwind CSS is embedded at compile time via `include_str!` and `asset!()` is skipped, so no `dx` bundler is required. If you launch the built binary directly after running `cargo test --features server`, run `cargo build --features native` so the native desktop binary is up to date.

### Run Tests & Checks

```sh
cargo test --features server
cargo clippy --all-targets --features server -- -D warnings
cargo check --target wasm32-unknown-unknown --features web
node --test worker/*.test.ts
```

## Cloudflare Workers Deployment (`monoxus.com`)

The site builds as pre-rendered Dioxus SSG HTML + WebAssembly hydration static assets (`./dist`) fronted by a lightweight Cloudflare Worker (`worker/index.ts`) that handles `/docs` redirects and `Accept: text/markdown` content negotiation on `/docs/*`.

### CI/CD Secrets

Configure the following repository secrets in GitHub Actions for `.github/workflows/deploy-site.yml`:

- `CLOUDFLARE_API_TOKEN`
- `CLOUDFLARE_ACCOUNT_ID`

### Manual Build & Verify

```sh
rm -rf target/dx/monoxus-site/release/web/public
dx build --release --platform web --ssg
rm -rf dist && mkdir -p dist
cp -R target/dx/monoxus-site/release/web/public/. dist/
mv dist/404/index.html dist/404.html && rmdir dist/404
cp -R public/. dist/
./scripts/check_export.sh
npx wrangler deploy
```

### Custom Domain (`https://monoxus.com`)

- Apex `monoxus.com` is bound directly to the `monoxus-site` Worker via `routes` (`"custom_domain": true`) in `wrangler.jsonc`, with `"workers_dev": false` and `"preview_urls": true`.
- `www.monoxus.com/*` redirects with `308 Permanent Redirect` to `https://monoxus.com/$1` via a Cloudflare Redirect Rule (`http_request_dynamic_redirect`) backed by a proxied `www` DNS record (`AAAA 100::`).
- Deploy updates via `npx wrangler deploy` or by pushing to `main`.
