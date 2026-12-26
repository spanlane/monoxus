/**
 * Edge URL redirects for monoxus.com.
 *
 * Kept in Worker code rather than `_redirects` so rule order is deterministic
 * and covered by unit tests alongside `wrangler.jsonc` `run_worker_first`.
 * Query strings are preserved.
 */

export type RedirectRule = {
	/** Exact pathname (without trailing slash) to match. */
	from: string;
	/** Destination pathname. */
	to: string;
	status: 307 | 308;
};

export const REDIRECT_RULES: readonly RedirectRule[] = [
	{ from: "/docs", to: "/docs/overview/introduction", status: 308 },
	{ from: "/docs/introduction", to: "/docs/overview/introduction", status: 308 },
	{ from: "/docs/getting-started", to: "/docs/overview/getting-started", status: 308 },
	{ from: "/docs/roadmap", to: "/docs/overview/introduction", status: 308 },
	{ from: "/docs/overview/roadmap", to: "/docs/overview/introduction", status: 308 },
	{ from: "/docs/components", to: "/docs/components/button", status: 308 },
	{ from: "/docs/components/dropdown-menu", to: "/docs/components/menu", status: 308 },
	{ from: "/docs/components/dropdown-menu.md", to: "/docs/components/menu.md", status: 308 },
	{ from: "/docs/components/hover-card", to: "/docs/components/preview-card", status: 308 },
	{ from: "/docs/components/hover-card.md", to: "/docs/components/preview-card.md", status: 308 },
	{ from: "/docs/components/pin-input", to: "/docs/components/otp-field", status: 308 },
	{ from: "/docs/components/pin-input.md", to: "/docs/components/otp-field.md", status: 308 },
	{ from: "/storybooxus", to: "/storybooxus/button", status: 308 },
];

/**
 * Path patterns that `wrangler.jsonc` `assets.run_worker_first` must include
 * so every rule above reaches the Worker.
 */
export const REDIRECT_PATHS = ["/docs", "/docs/*", "/storybooxus", "/storybooxus/"] as const;

export type Redirect = {
	location: string;
	status: 307 | 308;
};

/**
 * Returns the redirect for a request URL, or `null` when no rule matches.
 */
export function resolveRedirect(url: URL): Redirect | null {
	const pathname = url.pathname.replace(/\/+$/, "") || "/";
	for (const rule of REDIRECT_RULES) {
		if (rule.from === pathname) {
			return {
				location: `${rule.to}${url.search}`,
				status: rule.status,
			};
		}
	}
	return null;
}
