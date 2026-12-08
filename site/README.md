# monoxus-site

Official documentation and interactive showcase website for [Monoxus](https://github.com/spanlane/monoxus) headless Dioxus primitives.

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

### Run Tests

```sh
cargo test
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

### Custom Domain Cutover (`monoxus.com`)

1. Register `monoxus.com` and onboard it to Cloudflare.
2. Uncomment the `routes` block for `monoxus.com` and `www.monoxus.com` in `wrangler.jsonc`.
3. Set `"workers_dev": false` in `wrangler.jsonc` once the custom domain routes are live.
4. Deploy via `npx wrangler deploy` or by pushing to `main`.
