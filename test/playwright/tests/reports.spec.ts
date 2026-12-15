// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 ndaal Gesellschaft für Sicherheit in der Informationstechnik mbH & Co KG, Cologne
// SPDX-FileCopyrightText: Author: Pierre Gronau <Pierre.Gronau@ndaal.eu>

// End-to-end coverage of the reports shieldbom renders for a browser.
//
// shieldbom has no web UI: its browser-facing output is the static HTML scan
// report (`--format html`) and the EU CRA report (`--format cra`). run.sh
// renders four of them from fixed fixtures (test/fixtures) and serves them
// over HTTPS:
//
//   /report.html    examples/smart-gateway-firmware.cdx.json, HTML report
//   /cra.html       the same SBOM, CRA report with full product metadata
//   /xss.html       test/fixtures/xss-probe.cdx.json, HTML report
//   /xss-cra.html   the XSS probe, CRA report with script in the metadata
//
// Groups: rendering and content, script injection (every payload sets
// window.__shieldbomXss if it runs), self-containment (no request leaves the
// page), and WCAG 2.2 AA via axe-core (skills/playwright-axe-core).
//
// The file self-skips when the report server is not reachable, as the
// skills/playwright convention asks.

import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import type { Result } from 'axe-core';

const BASE = process.env.BASE_URL ?? '';

test.beforeAll(async ({ request }) => {
	let up = false;
	try {
		up = (await request.get('/health', { timeout: 10_000 })).ok();
	} catch {
		up = false;
	}
	test.skip(!up, `report server not reachable at ${BASE}: start it with test/playwright/run.sh`);
});

/** Open a report and collect every page error, console error and dialog. */
async function open(page: Page, path: string): Promise<{ problems: string[] }> {
	const problems: string[] = [];
	page.on('pageerror', (err) => problems.push(`pageerror: ${String(err)}`));
	page.on('console', (msg) => {
		if (msg.type() === 'error') problems.push(`console: ${msg.text()}`);
	});
	page.on('dialog', async (dialog) => {
		problems.push(`dialog: ${dialog.message()}`);
		await dialog.dismiss();
	});
	const response = await page.goto(path, { waitUntil: 'load' });
	expect(response?.status(), `GET ${path}`).toBe(200);
	return { problems };
}

/** The value every XSS payload in the fixtures writes when it executes. */
async function xssMarker(page: Page): Promise<unknown> {
	return page.evaluate(() => (window as unknown as { __shieldbomXss?: unknown }).__shieldbomXss);
}

test.describe('HTML scan report', () => {
	test('renders the summary, components, vulnerabilities and license issues', async ({ page }) => {
		const { problems } = await open(page, '/report.html');
		await expect(page).toHaveTitle('ShieldBOM Scan Report');
		await expect(page.getByRole('heading', { level: 1 })).toHaveText('ShieldBOM Scan Report');
		await expect(page.getByRole('heading', { name: 'Components (8)' })).toBeVisible();
		await expect(page.getByRole('heading', { name: 'Vulnerabilities (2)' })).toBeVisible();
		await expect(page.getByRole('heading', { name: 'License Issues (1)' })).toBeVisible();

		for (const name of ['openssl', 'mbedtls', 'freertos', 'lwip', 'zlib', 'cjson', 'mosquitto', 'busybox']) {
			await expect(page.getByRole('cell', { name, exact: true }).first()).toBeVisible();
		}

		const critical = page.getByRole('row').filter({ hasText: 'FIXTURE-0001' });
		await expect(critical).toContainText('zlib');
		await expect(critical.locator('.severity-badge')).toHaveClass(/severity-critical/);
		const high = page.getByRole('row').filter({ hasText: 'FIXTURE-0002' });
		await expect(high).toContainText('openssl');
		await expect(high.locator('.severity-badge')).toHaveClass(/severity-high/);

		await expect(page.getByRole('row').filter({ hasText: 'busybox' }).last()).toContainText('GPL-2.0-only');
		expect(problems).toEqual([]);
	});
});

test.describe('EU CRA report', () => {
	test('shows the supplied product identification and the checklist', async ({ page }) => {
		const { problems } = await open(page, '/cra.html');
		await expect(page).toHaveTitle('EU CRA Compliance Report - Smart Gateway');
		await expect(page.getByRole('heading', { level: 1 })).toHaveText(
			'EU Cyber Resilience Act (CRA) Compliance Report',
		);
		await expect(page.locator('.subtitle')).toHaveText('Smart Gateway \u2014 version 2.4.1');
		for (const text of ['Acme Industrial GmbH', '5 years from 2026-01-01', 'Signed OTA updates over HTTPS']) {
			await expect(page.getByText(text, { exact: true }).first()).toBeVisible();
		}
		await expect(page.locator('[class^="status-"]').first()).toBeVisible();
		expect(await page.locator('[class^="status-"]').count()).toBeGreaterThanOrEqual(5);
		await expect(page.getByRole('row').filter({ hasText: 'FIXTURE-0001' })).toContainText('zlib');
		expect(problems).toEqual([]);
	});
});

test.describe('script injection', () => {
	for (const path of ['/xss.html', '/xss-cra.html']) {
		test(`${path}: SBOM, database and metadata payloads render as text and never run`, async ({ page }) => {
			const { problems } = await open(page, path);
			expect(await xssMarker(page), 'a payload executed').toBeUndefined();
			expect(problems, 'a payload produced an error or a dialog').toEqual([]);
			// No element from a payload reached the DOM.
			expect(await page.locator('img[src="x"], svg[onload], [onerror]').count()).toBe(0);
			expect(await page.locator('script').count()).toBe(0);
		});
	}

	test('the payloads are shown literally', async ({ page }) => {
		await open(page, '/xss.html');
		await expect(page.getByText('<svg onload="window.__shieldbomXss = 5">').first()).toBeVisible();
		await expect(page.getByText(/<script>window\.__shieldbomXss = 1<\/script>/).first()).toBeVisible();
	});

	test('CRA metadata is shown literally', async ({ page }) => {
		await open(page, '/xss-cra.html');
		await expect(page.getByText('<script>window.__shieldbomXss = 7</script>').first()).toBeVisible();
		await expect(page.getByText('<img src=x onerror="window.__shieldbomXss = 6">').first()).toBeVisible();
	});
});

test.describe('self-contained reports', () => {
	for (const path of ['/report.html', '/cra.html']) {
		test(`${path} loads nothing beyond itself`, async ({ page }) => {
			const requests: string[] = [];
			page.on('request', (req) => requests.push(req.url()));
			await open(page, path);
			expect(requests).toEqual([new URL(path, BASE).toString()]);
		});
	}
});

/** One readable line per axe finding: impact, rule, help, URL and selectors. */
function formatViolations(violations: Result[]): string {
	return violations
		.map((v) => {
			const where = v.nodes.map((n) => n.target.join(' ')).join('\n      ');
			return `${v.impact?.toUpperCase()} ${v.id}: ${v.help}\n    ${v.helpUrl}\n      ${where}`;
		})
		.join('\n\n');
}

test.describe('accessibility (WCAG 2.2 AA, axe-core)', () => {
	for (const path of ['/report.html', '/cra.html']) {
		test(`${path} has no WCAG 2.2 AA violations`, async ({ page }) => {
			await open(page, path);
			const results = await new AxeBuilder({ page })
				.withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
				.analyze();
			expect(results.violations, formatViolations(results.violations)).toEqual([]);
		});
	}
});
