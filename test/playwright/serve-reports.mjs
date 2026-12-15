// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 ndaal Gesellschaft für Sicherheit in der Informationstechnik mbH & Co KG, Cologne
// SPDX-FileCopyrightText: Author: Pierre Gronau <Pierre.Gronau@ndaal.eu>
//
// serve-reports.mjs — serve the generated shieldbom reports over HTTPS for
// the Playwright suite. shieldbom has no web UI; its browser-facing output is
// the static HTML and EU CRA reports, so this tiny server stands in for
// "the app": a fixed list of files, GET/HEAD only, TLS 1.2 minimum.
//
// Usage: node serve-reports.mjs <site-dir> <cert.pem> <key.pem> <port>
// Prints "listening on https://localhost:<port>" once ready.

import { readFileSync, readdirSync } from 'node:fs';
import { createServer } from 'node:https';
import { basename, join } from 'node:path';

const [siteDir, certFile, keyFile, portArg] = process.argv.slice(2);
if (!siteDir || !certFile || !keyFile || !portArg) {
	console.error('usage: node serve-reports.mjs <site-dir> <cert.pem> <key.pem> <port>');
	process.exit(64);
}
const port = Number(portArg);
if (!Number.isInteger(port) || port < 1 || port > 65535) {
	console.error(`invalid port: ${portArg}`);
	process.exit(64);
}

// The file list is read once: no path from a request ever reaches the file
// system, so there is no traversal to defend against.
const pages = new Map(
	readdirSync(siteDir)
		.filter((name) => name.endsWith('.html'))
		.map((name) => [`/${basename(name)}`, readFileSync(join(siteDir, name))]),
);
pages.set('/health', Buffer.from('ok'));

const server = createServer(
	{
		cert: readFileSync(certFile),
		key: readFileSync(keyFile),
		minVersion: 'TLSv1.2',
	},
	(req, res) => {
		const path = new URL(req.url ?? '/', 'https://localhost').pathname;
		if (req.method !== 'GET' && req.method !== 'HEAD') {
			res.writeHead(405, { Allow: 'GET, HEAD' }).end();
			return;
		}
		const body = pages.get(path);
		if (!body) {
			res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' }).end('not found');
			return;
		}
		res.writeHead(200, {
			'Content-Type': path === '/health' ? 'text/plain; charset=utf-8' : 'text/html; charset=utf-8',
			'Content-Length': body.length,
			'Cache-Control': 'no-store',
			'X-Content-Type-Options': 'nosniff',
		});
		res.end(req.method === 'HEAD' ? undefined : body);
	},
);

server.listen(port, '127.0.0.1', () => {
	console.log(`listening on https://localhost:${port} (${pages.size - 1} report(s))`);
});
for (const signal of ['SIGINT', 'SIGTERM']) {
	process.on(signal, () => server.close(() => process.exit(0)));
}
