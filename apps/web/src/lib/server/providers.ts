import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';

export type ProviderType = 'ollama' | 'openai';

export type Provider = {
	id: string;
	name: string;
	type: ProviderType;
	baseURL?: string;
	apiKey?: string;
	models: string[];
};

type Store = { providers: Provider[]; default?: { providerID: string; model: string } };

const FILE = resolve(process.env.USERPROFILE ?? process.env.HOME ?? '.', '.wor-ui/providers.json');

const builtin: Provider = {
	id: 'ollama',
	name: 'Ollama (local)',
	type: 'ollama',
	baseURL: 'http://127.0.0.1:11434',
	models: ['lfm3:1.7b']
};

function read(): Store {
	if (!existsSync(FILE)) return { providers: [builtin] };
	try {
		const s = JSON.parse(readFileSync(FILE, 'utf8')) as Store;
		if (!s.providers?.length) s.providers = [builtin];
		return s;
	} catch {
		return { providers: [builtin] };
	}
}

function write(s: Store) {
	mkdirSync(dirname(FILE), { recursive: true });
	writeFileSync(FILE, JSON.stringify(s, null, 2), 'utf8');
}

const mask = (p: Provider) => ({ ...p, apiKey: undefined, hasKey: Boolean(p.apiKey) });

export function listProviders() {
	const s = read();
	return {
		data: s.providers.map(mask),
		default:
			s.default && s.providers.some((p) => p.id === s.default!.providerID)
				? s.default
				: { providerID: s.providers[0].id, model: s.providers[0].models[0] }
	};
}

export function getProvider(id: string) {
	return read().providers.find((p) => p.id === id);
}

export function addProvider(input: {
	name: string;
	type: ProviderType;
	baseURL?: string;
	apiKey?: string;
	models: string[];
}) {
	const s = read();
	const name = String(input.name ?? '').trim();
	if (!name) throw new Error('ต้องมีชื่อ provider');
	const type: ProviderType = input.type === 'openai' ? 'openai' : 'ollama';
	const baseURL = input.baseURL?.trim() || undefined;
	const models = (input.models ?? []).map((m) => String(m).trim()).filter(Boolean);
	if (!models.length) throw new Error('ต้องมีอย่างน้อย 1 model');
	if (type === 'openai' && !baseURL) throw new Error('openai-compatible ต้องมี baseURL');

	const existing = s.providers.find((p) => p.type === type && (p.baseURL ?? '') === (baseURL ?? ''));
	if (existing) {
		existing.models = [...new Set([...existing.models, ...models])];
		if (input.apiKey) existing.apiKey = input.apiKey.trim();
		if (name) existing.name = name;
		write(s);
		return { ...mask(existing), merged: true };
	}

	let id = name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'provider';
	let i = 2;
	while (s.providers.some((p) => p.id === id)) id = `${id}-${i++}`;

	const p: Provider = { id, name, type, baseURL, apiKey: input.apiKey?.trim() || undefined, models };
	s.providers.push(p);
	write(s);
	return { ...mask(p), merged: false };
}

export function setDefault(providerID: string, model: string) {
	const s = read();
	const p = s.providers.find((x) => x.id === providerID);
	if (!p) throw new Error('ไม่พบ provider');
	if (!p.models.includes(model)) {
		p.models.push(model);
	}
	s.default = { providerID, model };
	write(s);
	return s.default;
}

export function removeProvider(id: string) {
	if (id === 'ollama') throw new Error('ลบ provider พื้นฐานไม่ได้');
	const s = read();
	s.providers = s.providers.filter((p) => p.id !== id);
	if (s.default?.providerID === id) s.default = undefined;
	write(s);
}