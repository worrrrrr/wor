import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';

let loaded = false;

/** SvelteKit 3 does not populate process.env from .env in this setup, so read it ourselves. */
function readEnvFile() {
	if (loaded) return;
	loaded = true;
	const p = resolve(process.cwd(), '.env');
	if (!existsSync(p)) return;
	for (const line of readFileSync(p, 'utf8').split(/\r?\n/)) {
		const m = /^\s*([A-Za-z0-9_]+)\s*=\s*(.*?)\s*$/.exec(line);
		if (!m || process.env[m[1]]) continue;
		process.env[m[1]] = m[2].replace(/^["']|["']$/g, '');
	}
}

function servicePassword() {
	try {
		const home = process.env.USERPROFILE ?? process.env.HOME ?? '';
		const p = resolve(home, '.config/opencode/service.json');
		return JSON.parse(readFileSync(p, 'utf8')).password ?? '';
	} catch {
		return '';
	}
}

export function engine() {
	readEnvFile();
	const url = (process.env.OPENCODE_URL || 'http://127.0.0.1:28894').replace(/\/+$/, '');
	const password = process.env.OPENCODE_PASSWORD || servicePassword();
	return { url, password };
}

export function authHeader() {
	return 'Basic ' + Buffer.from(`opencode:${engine().password}`).toString('base64');
}