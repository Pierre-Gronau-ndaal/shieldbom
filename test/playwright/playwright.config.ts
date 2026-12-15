// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 ndaal Gesellschaft für Sicherheit in der Informationstechnik mbH & Co KG, Cologne
// SPDX-FileCopyrightText: Author: Pierre Gronau <Pierre.Gronau@ndaal.eu>
//
// playwright.config.ts — strict / robust / secure / RFC-aligned baseline.
//
// Requires:
//   npm install --save-dev @playwright/test@<pinned-exact-version>
//   npx playwright install --with-deps chromium firefox webkit
//
// Every non-obvious setting below is annotated with the standard or CWE/OWASP
// entry it enforces, so a reviewer can audit intent without re-deriving it.

import { defineConfig, devices } from '@playwright/test';
import { existsSync, readFileSync } from 'node:fs';

const CI = !!process.env.CI;

// ───────────────────────────────────────────────────────────────────────────
// 0. FAIL-FAST ENVIRONMENT VALIDATION
//    Refuse to run against an unset or insecure target rather than silently
//    defaulting — an implicit http://localhost fallback is how test suites
//    end up exercising the wrong environment. RFC 3986 §3.1 defines the URI
//    scheme component this checks.
// ───────────────────────────────────────────────────────────────────────────
const BASE_URL = process.env.BASE_URL;
if (!BASE_URL) {
	throw new Error(
		'[playwright.config] BASE_URL is not set. Set it explicitly, e.g. ' +
			'BASE_URL=https://staging.example.internal — no implicit fallback.',
	);
}
if (!/^https:\/\//i.test(BASE_URL)) {
	throw new Error(
		`[playwright.config] BASE_URL must be an absolute https:// URI (RFC 3986 §3), got: ${BASE_URL}`,
	);
}

// Strict TypeScript is a precondition, not a suggestion: fail configuration
// load if tsconfig.json doesn't enforce it, rather than discovering loose
// typing at review time.
function assertStrictTsconfig(path = 'tsconfig.json'): void {
	if (!existsSync(path)) {
		throw new Error(`[playwright.config] ${path} not found; a strict tsconfig.json is required.`);
	}
	const raw = readFileSync(path, 'utf8');
	if (!/"strict"\s*:\s*true/.test(raw)) {
		throw new Error(`[playwright.config] ${path} must set "strict": true.`);
	}
}
assertStrictTsconfig();

export default defineConfig({
	testDir: './tests',
	testMatch: '**/*.spec.ts',
	outputDir: 'test-results',

	// ── 1. STRICTNESS ─────────────────────────────────────────────────────
	// A stray `.only` must never merge to main; a hung test must never hang
	// the run forever.
	forbidOnly: CI,
	timeout: 30_000, // per-test ceiling
	globalTimeout: CI ? 60 * 60_000 : undefined, // whole-run ceiling in CI
	expect: {
		timeout: 5_000,
		toHaveScreenshot: { maxDiffPixelRatio: 0.01 },
	},
	// Never let a test run silently rebaseline visual truth; rebaselining is
	// an explicit `--update-snapshots` act, reviewed like any other diff.
	updateSnapshots: 'none',
	snapshotPathTemplate: '{testDir}/__snapshots__/{testFilePath}/{arg}-{projectName}{ext}',

	// ── 2. ROBUSTNESS ─────────────────────────────────────────────────────
	// Bounded, observable retries — not zero (transient CI network jitter is
	// real) and not silent (every retry still gets a trace).
	fullyParallel: true,
	workers: CI ? 2 : undefined,
	retries: CI ? 2 : 0,
	reportSlowTests: { max: 5, threshold: 15_000 },
	preserveOutput: 'failures-only',
	quiet: false,
	reporter: [
		['list'],
		['html', { outputFolder: 'playwright-report', open: 'never' }],
		['junit', { outputFile: 'test-results/junit.xml' }],
	],

	// ── 8. Fail before any test starts if transport preconditions aren't
	// met (TLS version, URI scheme, locale tag) — see ./global-setup.ts.
	globalSetup: './global-setup.ts',

	use: {
		baseURL: BASE_URL,

		// ── 3. TRANSPORT SECURITY ───────────────────────────────────────
		// One deliberate relaxation, scoped and documented (CWE-295): ndaal dev
		// and CI targets terminate TLS with a self-signed certificate (the 81xx
		// listeners; the same reason the Bruno / testssl / sqlmap runners pass
		// --insecure), so a browser that rejects them cannot reach the app under
		// test at all. This suppresses certificate *validation* only — the
		// transport is still TLS, the scheme is still https (enforced above and
		// in ./global-setup.ts), and the negotiated protocol is still floored at
		// TLS 1.2 there. Against a publicly-trusted BASE_URL the flag is a
		// no-op; never point BASE_URL outside your own infrastructure with it on.
		ignoreHTTPSErrors: true, // self-signed dev/CI certs must stay reachable
		bypassCSP: false, // never bypass Content-Security-Policy (CWE-1021 / OWASP A05:2021)

		// ── 4. PERMISSIONS & ISOLATION ──────────────────────────────────
		// Deny-by-default; opt in per test with test.use({...}), never globally.
		permissions: [], // no geolocation/camera/mic/clipboard/notifications
		serviceWorkers: 'block', // deterministic network path; opt in per test if needed
		acceptDownloads: false, // opt in per test (CWE-434 unrestricted file download)

		// ── 5. DETERMINISM (RFC-ALIGNED LOCALE & TIME) ──────────────────
		// BCP 47 / RFC 5646 language tag, IANA time zone database identifier —
		// both validated again at runtime in global-setup.ts.
		locale: 'en-US',
		timezoneId: 'UTC',
		colorScheme: 'light',
		reducedMotion: 'reduce',
		forcedColors: 'none',

		// Explicit, non-infinite timeouts: a silent hang is a failed test, not
		// a suite that never finishes.
		actionTimeout: 10_000,
		navigationTimeout: 15_000,

		// Diagnostics captured only when something actually goes wrong.
		trace: 'on-first-retry',
		screenshot: 'only-on-failure',
		video: 'retain-on-failure',

		// ── 6. CREDENTIALS ───────────────────────────────────────────────
		// Never hardcode secrets in a config file (CWE-798). Wire from env or
		// a secret store; absent means "no HTTP Basic layer under test".
		httpCredentials: process.env.HTTP_BASIC_USER
			? { username: process.env.HTTP_BASIC_USER, password: process.env.HTTP_BASIC_PASS ?? '' }
			: undefined,

		// Identify test traffic explicitly rather than spoofing a browser UA
		// it isn't — helps WAF/log triage distinguish synthetic from real users.
		extraHTTPHeaders: {
			'User-Agent': 'ndaal-playwright-qa/1.0 (+https://ndaal.eu)',
		},

		launchOptions: {
			// The Chromium sandbox stays ON. Do not add --no-sandbox. If a CI
			// container lacks the namespaces the sandbox needs, fix the runner
			// (grant CAP_SYS_ADMIN, or use the official
			// mcr.microsoft.com/playwright image, which needs neither) instead
			// of disabling the sandbox.
			args: [],
		},
	},

	// ── 7. PROJECTS ──────────────────────────────────────────────────────
	// Three independent engines: a bug that only reproduces on one engine is
	// still a bug.
	projects: [
		{ name: 'chromium', use: { ...devices['Desktop Chrome'] } },
		{ name: 'firefox', use: { ...devices['Desktop Firefox'] } },
		{ name: 'webkit', use: { ...devices['Desktop Safari'] } },
	],

	// Uncomment only if this suite owns the app lifecycle; otherwise point
	// BASE_URL at an already-running, independently deployed target.
	// webServer: {
	// 	command: 'npm run start',
	// 	url: BASE_URL,
	// 	reuseExistingServer: !CI,
	// 	timeout: 60_000,
	// 	stdout: 'pipe',
	// 	stderr: 'pipe',
	// },
});
