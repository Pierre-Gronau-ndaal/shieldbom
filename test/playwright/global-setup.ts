// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 ndaal Gesellschaft für Sicherheit in der Informationstechnik mbH & Co KG, Cologne
// SPDX-FileCopyrightText: Author: Pierre Gronau <Pierre.Gronau@ndaal.eu>
//
// global-setup.ts — transport-level preconditions checked once, before any
// test starts. A suite that only discovers "TLS 1.0 is still enabled" or
// "the locale tag is malformed" mid-run has already wasted a CI slot.

import type { FullConfig } from '@playwright/test';
import { connect, type TLSSocket } from 'node:tls';
import { URL } from 'node:url';

// RFC 8446 (TLS 1.3) / RFC 5246 (TLS 1.2, deprecated but still acceptable).
// Anything older (RFC 6176 explicitly prohibits SSLv2/v3) is refused.
const MIN_ACCEPTABLE_PROTOCOLS = new Set(['TLSv1.3', 'TLSv1.2']);

function checkTls(hostname: string, port: number): Promise<void> {
	return new Promise((resolve, reject) => {
		const socket: TLSSocket = connect(
			{ host: hostname, port, servername: hostname, rejectUnauthorized: true },
			() => {
				const protocol = socket.getProtocol();
				socket.end();
				if (!protocol || !MIN_ACCEPTABLE_PROTOCOLS.has(protocol)) {
					reject(
						new Error(
							`[global-setup] ${hostname}:${port} negotiated ${protocol ?? 'unknown'}; ` +
								'refusing to test against anything weaker than TLSv1.2 (RFC 8446 / RFC 5246).',
						),
					);
					return;
				}
				resolve();
			},
		);
		socket.on('error', reject);
	});
}

export default async function globalSetup(config: FullConfig): Promise<void> {
	const baseURL = config.projects[0]?.use?.baseURL as string | undefined;
	if (!baseURL) {
		throw new Error('[global-setup] No baseURL configured.');
	}

	// RFC 3986 §3.1 — scheme must be https, no exceptions, no downgrade.
	const url = new URL(baseURL);
	if (url.protocol !== 'https:') {
		throw new Error(
			`[global-setup] baseURL must use the https scheme (RFC 3986 §3.1), got: ${url.protocol}`,
		);
	}

	const port = url.port ? Number(url.port) : 443;
	await checkTls(url.hostname, port);

	// BCP 47 / RFC 5646 — fail on a malformed language tag rather than let
	// the browser silently fall back to its own default locale.
	const locale = (config.projects[0]?.use?.locale as string) ?? 'en-US';
	try {
		Intl.getCanonicalLocales(locale);
	} catch {
		throw new Error(`[global-setup] Locale "${locale}" is not a valid BCP 47 language tag.`);
	}
}
