<script lang="ts">
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { onMount, tick } from 'svelte';
	import { Bot, MessagesSquare, Moon, Plug, Search, Settings, SquarePen, Sun } from '@lucide/svelte';
	import { clearCustomVariables, findTheme } from '#lib/themes';

	let { onCollapse = undefined, onSearch = undefined } = $props();

	let themeID = $state('light');
	let themeMode = $state<'light' | 'dark'>('light');
	let recents = $state<{ id: string; title: string }[]>([]);

	const at = (path: string) =>
		path === '/' ? page.url.pathname === '/' : page.url.pathname.startsWith(path);

	function syncThemeState() {
		const id = document.documentElement.dataset.theme ?? 'light';
		themeID = id;
		themeMode = id === 'custom' ? (document.documentElement.dataset.mode === 'dark' ? 'dark' : 'light') : findTheme(id).mode;
	}

	function applyTheme(nextThemeID: string) {
		clearCustomVariables();
		document.documentElement.dataset.theme = nextThemeID;
		localStorage.setItem('wor-theme', nextThemeID);
		syncThemeState();
	}

	function toggleTheme() {
		applyTheme(themeMode === 'dark' ? 'light' : 'dark');
	}

	const isDark = $derived(themeMode === 'dark');

	async function newChat() {
		if (page.url.pathname !== '/') await goto('/');
		await tick();
		window.dispatchEvent(new CustomEvent('wor:new-chat'));
	}

	onMount(async () => {
		const savedTheme = localStorage.getItem('wor-theme');
		if (savedTheme === 'custom') {
			themeID = 'custom';
			themeMode = document.documentElement.dataset.mode === 'dark' ? 'dark' : 'light';
		} else {
			applyTheme(findTheme(savedTheme).id);
		}
		window.addEventListener('wor:theme-changed', syncThemeState);
		try {
			const response = await fetch('/api/chats');
			const payload = await response.json();
			recents = (payload.data ?? []).slice(0, 6);
		} catch {
			/* engine offline */
		}
	});
</script>

<aside class="side">
	<div class="side-head">
		<a href="/" class="brand" style="padding: 0;">wor<span>-ui</span></a>
		<button class="ghost" style="margin-left: auto;" title="ค้นหา (Ctrl+K)" aria-label="ค้นหา" onclick={onSearch}>
			<Search size={15} />
		</button>
	</div>

	<nav class="nav">
		<button class="link" class:active={at('/')} onclick={newChat}>
			<span class="ico"><SquarePen size={16} /></span> New chat
		</button>
		<a href="/sessions" class:active={at('/sessions')}>
			<span class="ico"><MessagesSquare size={16} /></span> Sessions
		</a>
		<a href="/agent" class:active={at('/agent')}>
			<span class="ico"><Bot size={16} /></span> Agents
		</a>
		<a href="/providers" class:active={at('/providers')}>
			<span class="ico"><Plug size={16} /></span> Providers
		</a>
	</nav>

	{#if recents.length}
		<div class="side-sec">Recents</div>
		{#each recents as session (session.id)}
			<a class="recent" href={`/chat/${session.id}`} title={session.title}>
				{session.title}
			</a>
		{/each}
	{/if}

	<div class="side-foot">
		<div class="row" style="gap: 8px; min-width: 0;">
			<div class="avatar">W</div>
			<div class="muted" style="line-height: 1.3; font-size: 11.5px;">local user<br /><span style="color: var(--faint);">this machine</span></div>
		</div>
		<div class="row" style="gap: 2px;">
			<a class="ghost" href="/settings" title="Settings" aria-label="Settings"><Settings size={15} /></a>
			<button class="ghost" title="สลับธีม" aria-label="สลับธีม" onclick={toggleTheme}>
				{#if isDark}<Sun size={15} />{:else}<Moon size={15} />{/if}
			</button>
		</div>
	</div>
</aside>