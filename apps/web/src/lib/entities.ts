import type { UIMessage } from '@ai-sdk/svelte';
import { isTextUIPart } from 'ai';

/** Everything lives in the browser: no server, no API, no files. */

export type AgentDef = {
	id: string;
	name: string;
	model: string;
	instructions: string;
	updatedAt: number;
};

export type ProjectDef = {
	id: string;
	name: string;
	root: string;
	agentId: string | null;
	updatedAt: number;
};

export type ChatMeta = {
	id: string;
	title: string;
	agentId: string | null;
	projectId: string | null;
	updatedAt: number;
};

export type ChatBody = {
	id: string;
	messages: UIMessage[];
	updatedAt: number;
};

const K_AGENTS = 'wor:web:agents:v1';
const K_PROJECTS = 'wor:web:projects:v1';
const K_CHATS = 'wor:web:chats:v1';
const K_CHAT = (id: string) => `wor:web:chat:${id}`;

export function newId(prefix: string): string {
	const rand =
		typeof crypto !== 'undefined' && 'randomUUID' in crypto
			? crypto.randomUUID().slice(0, 8)
			: Math.random().toString(36).slice(2, 10);
	return `${prefix}_${rand}`;
}

function readList<T>(key: string): T[] {
	try {
		const raw = localStorage.getItem(key);
		const parsed = raw ? JSON.parse(raw) : [];
		return Array.isArray(parsed) ? (parsed as T[]) : [];
	} catch {
		return [];
	}
}

function writeList<T>(key: string, items: T[]): void {
	try {
		localStorage.setItem(key, JSON.stringify(items));
	} catch {
		// quota / private mode: keep the in-memory copy usable
	}
}

/* ---- agents ------------------------------------------------------------- */

export function loadAgents(): AgentDef[] {
	return readList<AgentDef>(K_AGENTS).sort((a, b) => b.updatedAt - a.updatedAt);
}
export function saveAgents(items: AgentDef[]): void {
	writeList(K_AGENTS, items);
}

/* ---- projects ----------------------------------------------------------- */

export function loadProjects(): ProjectDef[] {
	return readList<ProjectDef>(K_PROJECTS).sort((a, b) => b.updatedAt - a.updatedAt);
}
export function saveProjects(items: ProjectDef[]): void {
	writeList(K_PROJECTS, items);
}

/* ---- chats -------------------------------------------------------------- */

export function loadChatIndex(): ChatMeta[] {
	return readList<ChatMeta>(K_CHATS).sort((a, b) => b.updatedAt - a.updatedAt);
}
export function saveChatIndex(items: ChatMeta[]): void {
	writeList(K_CHATS, items);
}

export function loadChatBody(id: string): UIMessage[] {
	try {
		const raw = localStorage.getItem(K_CHAT(id));
		if (!raw) return [];
		const body = JSON.parse(raw) as ChatBody;
		return Array.isArray(body.messages) ? body.messages : [];
	} catch {
		return [];
	}
}

export function saveChatBody(id: string, messages: UIMessage[]): void {
	try {
		const body: ChatBody = { id, messages: messages.slice(-100), updatedAt: Date.now() };
		localStorage.setItem(K_CHAT(id), JSON.stringify(body));
	} catch {
		// ignore quota errors
	}
}

export function deleteChat(id: string): void {
	localStorage.removeItem(K_CHAT(id));
}

export function titleFrom(messages: UIMessage[]): string {
	const first = messages.find((m) => m.role === 'user');
	if (!first) return 'แชทใหม่';
	const text = (first.parts ?? [])
		.filter(isTextUIPart)
		.map((p) => p.text)
		.join(' ')
		.trim();
	return text ? text.slice(0, 60) : 'แชทใหม่';
}


/* ---- skills & plugins (local, customisable in the panel) ----------------- */

export type SkillDef = { id: string; name: string; detail: string; updatedAt: number };
export type PluginDef = {
	id: string;
	name: string;
	kind: 'ollama' | 'http' | 'mcp';
	endpoint: string;
	updatedAt: number;
};

const K_SKILLS = 'wor:web:skills:v1';
const K_PLUGINS = 'wor:web:plugins:v1';

export function loadSkills(): SkillDef[] {
	return readList<SkillDef>(K_SKILLS).sort((a, b) => b.updatedAt - a.updatedAt);
}
export function saveSkills(items: SkillDef[]): void {
	writeList(K_SKILLS, items);
}
export function loadPlugins(): PluginDef[] {
	return readList<PluginDef>(K_PLUGINS).sort((a, b) => b.updatedAt - a.updatedAt);
}
export function savePlugins(items: PluginDef[]): void {
	writeList(K_PLUGINS, items);
}
