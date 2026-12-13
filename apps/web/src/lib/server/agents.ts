import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { listProviders } from './providers';
import { TOOL_NAMES_BY_MODE } from './tools';

export type AgentMode = 'read-only' | 'read-write' | 'full';

export type Agent = {
	id: string;
	name: string;
	prompt: string;
	providerID: string;
	model: string;
	mode: AgentMode;
};

type Store = { agents: Agent[]; default?: string };

const FILE = resolve(process.env.USERPROFILE ?? process.env.HOME ?? '.', '.wor-ui/agents.json');

function seed(): Store {
	const p = listProviders();
	const providerID = p.default.providerID;
	const model = p.default.model;
	return {
		agents: [
			{
				id: 'general',
				name: 'General',
				prompt: 'You are a coding agent working inside a local project. Use tools to inspect files before answering. Reply short and concrete in the user language.',
				providerID,
				model,
				mode: 'read-only'
			}
		],
		default: 'general'
	};
}

function read(): Store {
	if (!existsSync(FILE)) return seed();
	try {
		const s = JSON.parse(readFileSync(FILE, 'utf8')) as Store;
		if (!s.agents?.length) return seed();
		return s;
	} catch {
		return seed();
	}
}

function write(s: Store) {
	mkdirSync(dirname(FILE), { recursive: true });
	writeFileSync(FILE, JSON.stringify(s, null, 2), 'utf8');
}

export function listAgents() {
	const s = read();
	return {
		data: s.agents.map((agent) => ({ ...agent, tools: TOOL_NAMES_BY_MODE[agent.mode] ?? [] })),
		default: s.default ?? s.agents[0].id
	};
}

export function getAgent(id: string) {
	return read().agents.find((a) => a.id === id);
}

export function addAgent(input: {
	name: string;
	prompt?: string;
	providerID: string;
	model: string;
	mode?: AgentMode;
}) {
	const s = read();
	const name = String(input.name ?? '').trim();
	if (!name) throw new Error('ต้องมีชื่อ agent');
	if (!input.model) throw new Error('ต้องเลือก model');

	let id = name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'agent';
	let i = 2;
	while (s.agents.some((a) => a.id === id)) id = `${id}-${i++}`;

	const mode: AgentMode =
		input.mode === 'full' ? 'full' : input.mode === 'read-write' ? 'read-write' : 'read-only';

	const a: Agent = {
		id,
		name,
		prompt: String(input.prompt ?? '').trim() || seed().agents[0].prompt,
		providerID: input.providerID,
		model: input.model,
		mode
	};
	s.agents.push(a);
	write(s);
	return a;
}

export function removeAgent(id: string) {
	const s = read();
	if (s.agents.length <= 1) throw new Error('ต้องมี agent อย่างน้อย 1 ตัว');
	s.agents = s.agents.filter((a) => a.id !== id);
	if (s.default === id) s.default = s.agents[0]?.id;
	write(s);
}