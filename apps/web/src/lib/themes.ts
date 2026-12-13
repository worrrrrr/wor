export type ThemeMode = 'light' | 'dark';

export type Theme = {
	id: string;
	name: string;
	mode: ThemeMode;
	preview: { surface: string; content: string; accent: string };
};

export const THEMES: Theme[] = [
	{ id: 'light', name: 'Light Modern', mode: 'light', preview: { surface: '#ffffff', content: '#191919', accent: '#0f766e' } },
	{ id: 'quiet-light', name: 'Quiet Light', mode: 'light', preview: { surface: '#f9f9f9', content: '#333333', accent: '#0b6fc2' } },
	{ id: 'solarized-light', name: 'Solarized Light', mode: 'light', preview: { surface: '#fdf6e3', content: '#073642', accent: '#268bd2' } },
	{ id: 'hc-light', name: 'Light High Contrast', mode: 'light', preview: { surface: '#ffffff', content: '#000000', accent: '#005ea8' } },
	{ id: 'dark', name: 'Dark Modern', mode: 'dark', preview: { surface: '#0b0e12', content: '#e8eef5', accent: '#6ee7c8' } },
	{ id: 'solarized-dark', name: 'Solarized Dark', mode: 'dark', preview: { surface: '#002b36', content: '#eee8d5', accent: '#2aa198' } },
	{ id: 'monokai', name: 'Monokai', mode: 'dark', preview: { surface: '#272822', content: '#f8f8f2', accent: '#a6e22e' } },
	{ id: 'tomorrow-night-blue', name: 'Tomorrow Night Blue', mode: 'dark', preview: { surface: '#002451', content: '#ffffff', accent: '#7fdbff' } },
	{ id: 'hc-dark', name: 'Dark High Contrast', mode: 'dark', preview: { surface: '#000000', content: '#ffffff', accent: '#6ee7c8' } }
];

export function findTheme(id: string | null | undefined) {
	return THEMES.find((theme) => theme.id === id) ?? THEMES.find((theme) => theme.id === 'light')!;
}

export type CustomColors = {
	surface: string;
	panel: string;
	text: string;
	muted: string;
	accent: string;
};

export const CUSTOM_VARIABLES = [
	'--surface-0',
	'--surface-1',
	'--surface-2',
	'--surface-3',
	'--content-1',
	'--content-2',
	'--content-3',
	'--border-subtle',
	'--border-strong',
	'--accent',
	'--accent-soft',
	'--danger',
	'--overlay-soft',
	'--shadow'
] as const;

export function isDarkColor(hex: string) {
	const value = hex.replace('#', '');
	const full = value.length === 3 ? value.split('').map((part) => part + part).join('') : value;
	const red = parseInt(full.slice(0, 2), 16) || 0;
	const green = parseInt(full.slice(2, 4), 16) || 0;
	const blue = parseInt(full.slice(4, 6), 16) || 0;
	const luminance = (0.2126 * red + 0.7152 * green + 0.0722 * blue) / 255;
	return luminance < 0.5;
}

export function buildCustomVariables(colors: CustomColors): Record<string, string> {
	const dark = isDarkColor(colors.surface);
	return {
		'--surface-0': colors.surface,
		'--surface-1': `color-mix(in oklab, ${colors.surface} 96%, ${colors.text})`,
		'--surface-2': colors.panel,
		'--surface-3': `color-mix(in oklab, ${colors.panel} 90%, ${colors.text})`,
		'--content-1': colors.text,
		'--content-2': colors.muted,
		'--content-3': `color-mix(in oklab, ${colors.muted} 55%, ${colors.surface})`,
		'--border-subtle': `color-mix(in oklab, ${colors.surface} 86%, ${colors.text})`,
		'--border-strong': `color-mix(in oklab, ${colors.surface} 74%, ${colors.text})`,
		'--accent': colors.accent,
		'--accent-soft': `color-mix(in oklab, ${colors.accent} 20%, ${colors.surface})`,
		'--on-accent': dark ? '#05221d' : '#ffffff',
		'--on-surface': colors.text,
		'--ring': colors.accent,
		'--danger': dark ? '#ff7b72' : '#c2372f',
		'--on-danger': dark ? '#2a0b0b' : '#ffffff',
		'--overlay-soft': dark ? 'rgba(0, 0, 0, .55)' : 'rgba(0, 0, 0, .25)',
		'--shadow': dark ? '0 18px 50px rgba(0, 0, 0, .45)' : '0 18px 50px rgba(0, 0, 0, .12)'
	};
}

export function applyCustomTheme(colors: CustomColors) {
	const variables = buildCustomVariables(colors);
	const root = document.documentElement;
	root.dataset.theme = 'custom';
	root.dataset.mode = isDarkColor(colors.surface) ? 'dark' : 'light';
	for (const [name, value] of Object.entries(variables)) root.style.setProperty(name, value);
	localStorage.setItem('wor-theme', 'custom');
	localStorage.setItem('wor-custom', JSON.stringify(colors));
}

export function clearCustomVariables() {
	const root = document.documentElement;
	for (const name of CUSTOM_VARIABLES) root.style.removeProperty(name);
	delete root.dataset.mode;
}