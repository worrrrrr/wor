import {
	DEFAULT_SETTINGS,
	listModels,
	loadSettings,
	makeChat,
	saveSettings,
	type Settings
} from './chat';
import {
	loadAgents,
	loadChatIndex,
	loadProjects,
	newId,
	saveAgents,
	saveChatIndex,
	saveProjects,
	titleFrom,
	type AgentDef,
	type ChatMeta,
	type ProjectDef
} from './entities';

/** Shared browser-only app state. No server, no load functions. */
export const app = $state({
	settings: { ...DEFAULT_SETTINGS } as Settings,
	models: [] as string[],
	reachable: null as boolean | null,
	loadingModels: true,
	theme: 'dark' as 'dark' | 'light',
	agents: [] as AgentDef[],
	projects: [] as ProjectDef[],
	chats: [] as ChatMeta[]
});

export async function refreshModels(): Promise<void> {
	app.loadingModels = true;
	try {
		const names = await listModels(app.settings.baseUrl);
		app.models = names;
		app.reachable = true;
		if (names.length && !names.includes(app.settings.model)) {
			patchSettings({ model: names[0] });
		}
	} catch {
		app.models = [];
		app.reachable = false;
	} finally {
		app.loadingModels = false;
	}
}

export function patchSettings(patch: Partial<Settings>): void {
	app.settings = { ...app.settings, ...patch };
	saveSettings(app.settings);
	if ('baseUrl' in patch) void refreshModels();
}

export function applyTheme(next: 'dark' | 'light'): void {
	app.theme = next;
	document.documentElement.dataset.theme = next;
	localStorage.setItem('wor:web:theme', next);
}

export function toggleTheme(): void {
	applyTheme(app.theme === 'dark' ? 'light' : 'dark');
}

export function init(): void {
	app.settings = loadSettings();
	loadSidebar();
	loadSkillsAndPlugins();
	app.agents = loadAgents();
	app.projects = loadProjects();
	app.chats = loadChatIndex();
	applyTheme(localStorage.getItem('wor:web:theme') === 'light' ? 'light' : 'dark');
	void refreshModels();
}

/* ---- agents ------------------------------------------------------------- */

export function upsertAgent(patch: Partial<AgentDef> & { id?: string }): AgentDef {
	const existing = patch.id ? app.agents.find((a) => a.id === patch.id) : undefined;
	const next: AgentDef = {
		id: existing?.id ?? newId('ag'),
		name: patch.name ?? existing?.name ?? 'agent ใหม่',
		model: patch.model ?? existing?.model ?? app.settings.model,
		instructions: patch.instructions ?? existing?.instructions ?? app.settings.instructions,
		updatedAt: Date.now()
	};
	app.agents = [next, ...app.agents.filter((a) => a.id !== next.id)];
	saveAgents(app.agents);
	return next;
}

export function removeAgent(id: string): void {
	app.agents = app.agents.filter((a) => a.id !== id);
	saveAgents(app.agents);
}

/* ---- projects ----------------------------------------------------------- */

export function upsertProject(patch: Partial<ProjectDef> & { id?: string }): ProjectDef {
	const existing = patch.id ? app.projects.find((p) => p.id === patch.id) : undefined;
	const next: ProjectDef = {
		id: existing?.id ?? newId('pr'),
		name: patch.name ?? existing?.name ?? 'โปรเจกต์ใหม่',
		root: patch.root ?? existing?.root ?? '',
		agentId: patch.agentId ?? existing?.agentId ?? null,
		updatedAt: Date.now()
	};
	app.projects = [next, ...app.projects.filter((p) => p.id !== next.id)];
	saveProjects(app.projects);
	return next;
}

export function removeProject(id: string): void {
	app.projects = app.projects.filter((p) => p.id !== id);
	saveProjects(app.projects);
}

/* ---- chats -------------------------------------------------------------- */

export function upsertChat(meta: Partial<ChatMeta> & { id: string }): ChatMeta {
	const existing = app.chats.find((c) => c.id === meta.id);
	const next: ChatMeta = {
		id: meta.id,
		title: meta.title ?? existing?.title ?? 'แชทใหม่',
		agentId: meta.agentId ?? existing?.agentId ?? null,
		projectId: meta.projectId ?? existing?.projectId ?? null,
		updatedAt: Date.now()
	};
	app.chats = [next, ...app.chats.filter((c) => c.id !== next.id)];
	saveChatIndex(app.chats);
	return next;
}

export function removeChat(id: string): void {
	app.chats = app.chats.filter((c) => c.id !== id);
	saveChatIndex(app.chats);
}

export function agentFor(chat: ChatMeta | undefined): AgentDef | undefined {
	if (!chat?.agentId) return undefined;
	return app.agents.find((a) => a.id === chat.agentId);
}

export function chatTitle(messages: Parameters<typeof titleFrom>[0]): string {
	return titleFrom(messages);
}

export { makeChat };

/* ---- sidebar preferences (customisable, like Orca's rail menu) ------------ */

export type SidebarView = 'chats' | 'agents' | 'projects' | 'skills' | 'plugins' | null;

export type SidebarPrefs = {
	autoHide: boolean;
	showChats: boolean;
	showProjects: boolean;
	showAgents: boolean;
	showSkills: boolean;
	showPlugins: boolean;
	compact: boolean;
	/** which view the panel shows; null = collapsed (VS Code activity bar behaviour) */
	view: SidebarView;
};

const SIDEBAR_KEY = 'wor:web:sidebar:v1';

export const DEFAULT_SIDEBAR: SidebarPrefs = {
	autoHide: false,
	showChats: true,
	showProjects: true,
	showAgents: true,
	showSkills: true,
	showPlugins: true,
	compact: false,
	view: 'chats'
};

export const sidebar = $state<SidebarPrefs>({ ...DEFAULT_SIDEBAR });

export function loadSidebar(): void {
	try {
		const raw = JSON.parse(localStorage.getItem(SIDEBAR_KEY) ?? '{}') as Partial<SidebarPrefs>;
		Object.assign(sidebar, DEFAULT_SIDEBAR, raw);
	} catch {
		Object.assign(sidebar, DEFAULT_SIDEBAR);
	}
}

export function setSidebar(patch: Partial<SidebarPrefs>): void {
	Object.assign(sidebar, patch);
	try {
		localStorage.setItem(SIDEBAR_KEY, JSON.stringify({ ...sidebar }));
	} catch {
		// ignore quota errors
	}
}


/* ---- skills / plugins state --------------------------------------------- */

import {
	loadPlugins,
	loadSkills,
	savePlugins,
	saveSkills,
	type PluginDef,
	type SkillDef
} from './entities';

export const skillsState = $state({ items: [] as SkillDef[] });
export const pluginsState = $state({ items: [] as PluginDef[] });

export function loadSkillsAndPlugins(): void {
	skillsState.items = loadSkills();
	pluginsState.items = loadPlugins();
}

export function upsertSkill(patch: Partial<SkillDef>): SkillDef {
	const next: SkillDef = {
		id: patch.id ?? newId('sk'),
		name: patch.name?.trim() || 'skill ใหม่',
		detail: patch.detail ?? '',
		updatedAt: Date.now()
	};
	skillsState.items = [next, ...skillsState.items.filter((s) => s.id !== next.id)];
	saveSkills(skillsState.items);
	return next;
}

export function removeSkill(id: string): void {
	skillsState.items = skillsState.items.filter((s) => s.id !== id);
	saveSkills(skillsState.items);
}

export function upsertPlugin(patch: Partial<PluginDef>): PluginDef {
	const next: PluginDef = {
		id: patch.id ?? newId('pl'),
		name: patch.name?.trim() || 'plugin ใหม่',
		kind: patch.kind ?? 'ollama',
		endpoint: patch.endpoint ?? '',
		updatedAt: Date.now()
	};
	pluginsState.items = [next, ...pluginsState.items.filter((p) => p.id !== next.id)];
	savePlugins(pluginsState.items);
	return next;
}

export function removePlugin(id: string): void {
	pluginsState.items = pluginsState.items.filter((p) => p.id !== id);
	savePlugins(pluginsState.items);
}



