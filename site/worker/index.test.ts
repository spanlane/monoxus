// Run with: node --test worker/*.test.ts
import assert from "node:assert/strict";
import { test } from "node:test";
import worker, { type Env } from "./index.ts";

type MockRoute = (request: Request) => Response;

function createMockEnv(
	routes: Record<string, MockRoute>,
	fallback: MockRoute = () =>
		new Response("<!doctype html><html><body>Not Found</body></html>", {
			status: 404,
			headers: { "Content-Type": "text/html; charset=utf-8" },
		}),
): { env: Env; seenUrls: string[] } {
	const seenUrls: string[] = [];
	const env: Env = {
		ASSETS: {
			async fetch(request: Request): Promise<Response> {
				const url = new URL(request.url);
				seenUrls.push(url.pathname);
				const handler = routes[url.pathname];
				return handler ? handler(request) : fallback(request);
			},
		},
	};
	return { env, seenUrls };
}

const DEFAULT_ROUTES: Record<string, MockRoute> = {
	"/docs/components/button": () =>
		new Response("<!doctype html><html><body>Button HTML</body></html>", {
			status: 200,
			headers: { "Content-Type": "text/html; charset=utf-8" },
		}),
	"/docs/components/button.md": () =>
		new Response("# Button\n\nPolymorphic headless button.\n", {
			status: 200,
			headers: { "Content-Type": "text/plain; charset=utf-8" },
		}),
};

test("GET /docs returns 308 redirect to /docs/overview/introduction", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(new Request("https://monoxus.com/docs"), env);
	assert.equal(res.status, 308);
	assert.equal(res.headers.get("Location"), "/docs/overview/introduction");
	assert.deepEqual(seenUrls, []);
});

test("GET /storybooxus returns 308 redirect to /storybooxus/button", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(new Request("https://monoxus.com/storybooxus"), env);
	assert.equal(res.status, 308);
	assert.equal(res.headers.get("Location"), "/storybooxus/button");
	assert.deepEqual(seenUrls, []);
});

test("GET /docs/components/button with Accept: text/html serves HTML with Vary: Accept", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://monoxus.com/docs/components/button", {
			headers: { Accept: "text/html,application/xhtml+xml" },
		}),
		env,
	);
	assert.equal(res.status, 200);
	assert.match(res.headers.get("Content-Type") ?? "", /text\/html/);
	assert.equal(res.headers.get("Vary"), "Accept");
	assert.match(await res.text(), /Button HTML/);
	assert.deepEqual(seenUrls, ["/docs/components/button"]);
});

test("GET /docs/components/button with Accept: text/markdown serves button.md with Vary: Accept", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://monoxus.com/docs/components/button", {
			headers: { Accept: "text/markdown" },
		}),
		env,
	);
	assert.equal(res.status, 200);
	assert.equal(res.headers.get("Content-Type"), "text/markdown; charset=utf-8");
	assert.equal(res.headers.get("Vary"), "Accept");
	assert.match(await res.text(), /^# Button/);
	assert.deepEqual(seenUrls, ["/docs/components/button.md"]);
});

test("GET /docs/components/button/ (trailing slash) with Accept: text/markdown serves button.md directly", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://monoxus.com/docs/components/button/", {
			headers: { Accept: "text/markdown" },
		}),
		env,
	);
	assert.equal(res.status, 200);
	assert.equal(res.headers.get("Content-Type"), "text/markdown; charset=utf-8");
	assert.equal(res.headers.get("Vary"), "Accept");
	assert.match(await res.text(), /^# Button/);
	assert.deepEqual(seenUrls, ["/docs/components/button.md"]);
});

test("GET /docs/components/button.md serves .md directly without re-negotiation", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://monoxus.com/docs/components/button.md", {
			headers: { Accept: "text/markdown" },
		}),
		env,
	);
	assert.equal(res.status, 200);
	assert.equal(res.headers.get("Vary"), "Accept");
	assert.match(await res.text(), /^# Button/);
	assert.deepEqual(seenUrls, ["/docs/components/button.md"]);
});

test("GET /docs/components/does-not-exist with Accept: text/markdown falls through to 404", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://monoxus.com/docs/components/does-not-exist", {
			headers: { Accept: "text/markdown" },
		}),
		env,
	);
	assert.equal(res.status, 404);
	assert.match(res.headers.get("Content-Type") ?? "", /text\/html/);
	assert.equal(res.headers.get("Vary"), "Accept");
	assert.deepEqual(seenUrls, [
		"/docs/components/does-not-exist.md",
		"/docs/components/does-not-exist",
	]);
});

test("never mislabels 200 HTML fallback as text/markdown when .md asset returns text/html", async () => {
	const { env } = createMockEnv({
		"/docs/components/missing.md": () =>
			new Response("<!doctype html><html><body>Fallback</body></html>", {
				status: 200,
				headers: { "Content-Type": "text/html; charset=utf-8" },
			}),
	});
	const res = await worker.fetch(
		new Request("https://monoxus.com/docs/components/missing", {
			headers: { Accept: "text/markdown" },
		}),
		env,
	);
	assert.equal(res.status, 404);
	assert.doesNotMatch(res.headers.get("Content-Type") ?? "", /text\/markdown/);
	assert.equal(res.headers.get("Vary"), "Accept");
});

test("preserves existing Vary tokens without duplicating Accept", async () => {
	const { env } = createMockEnv({
		"/docs/components/already-vary": () =>
			new Response("<html></html>", {
				status: 200,
				headers: {
					"Content-Type": "text/html; charset=utf-8",
					Vary: "Accept",
				},
			}),
		"/docs/components/encoding-vary": () =>
			new Response("<html></html>", {
				status: 200,
				headers: {
					"Content-Type": "text/html; charset=utf-8",
					Vary: "Accept-Encoding",
				},
			}),
	});

	const res1 = await worker.fetch(
		new Request("https://monoxus.com/docs/components/already-vary"),
		env,
	);
	assert.equal(res1.headers.get("Vary"), "Accept");

	const res2 = await worker.fetch(
		new Request("https://monoxus.com/docs/components/encoding-vary"),
		env,
	);
	assert.equal(res2.headers.get("Vary"), "Accept-Encoding, Accept");
});
