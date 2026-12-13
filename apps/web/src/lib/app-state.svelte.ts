import {
	DEFAULT_SETTINGS,
	listModels,
	loadSettings,
	saveSettings,
	type Settings
} from './chat';

/** Shared browser-only app state. No server, no load functions. */
export const app = $state({
	settings: { ...DEFAULT_SETTINGS } as Settings,
	models: [] as string[],
	reachable: null as boolean | null,
	loadingModels: true,
	theme: 'dark' as 'dark' | 'light',
	/** bump to start a fresh chat */
	chatKey: 0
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

export function newChat(): void {
	app.chatKey += 1;
}

export function init(): void {
	app.settings = loadSettings();
	applyTheme(localStorage.getItem('wor:web:theme') === 'light' ? 'light' : 'dark');
	void refreshModels();
}
