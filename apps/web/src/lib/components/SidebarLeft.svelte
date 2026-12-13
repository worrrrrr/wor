<script lang="ts">
	import { page } from '$app/state';
	import { Bot, FolderKanban, MessagesSquare, Moon, Plus, Sun } from '@lucide/svelte';

	type Props = {
		models: string[];
		model: string;
		theme: 'dark' | 'light';
		loading: boolean;
		onNew: () => void;
		onPickModel: (model: string) => void;
		onToggleTheme: () => void;
	};

	let { models, model, theme, loading, onNew, onPickModel, onToggleTheme }: Props = $props();

	let query = $state('');
	const shown = $derived(
		query
			? models.filter((m) => m.toLowerCase().includes(query.toLowerCase()))
			: models
	);

	const path = $derived(page.url.pathname);
	const nav = $derived([
		{ href: '/chat', label: 'แชท', icon: MessagesSquare, active: path.startsWith('/chat') },
		{ href: '/project', label: 'โปรเจกต์', icon: FolderKanban, active: path.startsWith('/project') },
		{ href: '/agent', label: 'Agents', icon: Bot, active: path.startsWith('/agent') }
	]);
</script>

<aside class="side side-inner">
	<div class="head">
		<span class="brand">wor</span>
	</div>

	<button class="row new" type="button" onclick={onNew}>
		<Plus size={16} />
		<span class="label">แชทใหม่</span>
	</button>

	<nav class="nav">
		{#each nav as item (item.href)}
			<a class="row" href={item.href} aria-current={item.active ? 'true' : undefined}>
				<item.icon size={16} />
				<span class="label">{item.label}</span>
			</a>
		{/each}
	</nav>

	<div class="section">
		<div class="section-head">
			<span>โมเดล</span>
		</div>
		<input class="search" bind:value={query} placeholder="ค้นหาโมเดล" aria-label="ค้นหาโมเดล" />
		<div class="list">
			{#if loading}
				<p class="muted">กำลังโหลดรายการโมเดล…</p>
			{:else if shown.length === 0}
				<p class="muted">ไม่พบโมเดล — ตรวจว่า ollama รันอยู่</p>
			{:else}
				{#each shown as name (name)}
					<button
						class="row"
						type="button"
						aria-current={name === model ? 'true' : undefined}
						onclick={() => onPickModel(name)}
					>
						<span class="dot" data-on={name === model}></span>
						<span class="label">{name}</span>
					</button>
				{/each}
			{/if}
		</div>
	</div>

	<div class="foot">
		<span class="muted"><MessagesSquare size={14} /> เก็บในแท็บนี้เท่านั้น</span>
		<button
			class="row theme"
			type="button"
			title={theme === 'dark' ? 'สลับเป็นธีมสว่าง' : 'สลับเป็นธีมมืด'}
			aria-label={theme === 'dark' ? 'สลับเป็นธีมสว่าง' : 'สลับเป็นธีมมืด'}
			onclick={onToggleTheme}
		>
			{#if theme === 'dark'}
				<Sun size={16} />
			{:else}
				<Moon size={16} />
			{/if}
		</button>
	</div>
</aside>

<style>
	.side-inner {
		display: flex;
		flex-direction: column;
		gap: var(--card-gap);
		padding: var(--space-6);
		min-height: 0;
		height: 100%;
	}

	.head {
		display: flex;
		align-items: center;
		height: var(--toggle-size);
		padding-left: 44px; /* leave room for the fixed left toggle */
	}

	.brand {
		font-size: var(--text-md);
		font-weight: var(--weight-bold);
		letter-spacing: -0.01em;
	}

	.nav {
		display: grid;
		gap: 2px;
	}

	.new {
		justify-content: flex-start;
		font-weight: var(--weight-medium);
	}

	.nav .row {
		text-decoration: none;
	}

	.section {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
		min-height: 0;
		flex: 1;
		margin-top: var(--space-4);
	}

	.section-head {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		color: var(--text-faint);
		font-size: var(--text-xs);
		text-transform: uppercase;
		letter-spacing: 0.04em;
	}

	.search {
		width: 100%;
		padding: var(--space-4) var(--space-5);
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-md);
		background: var(--surface-1);
		color: var(--text);
		font: inherit;
		font-size: var(--text-sm);
	}

	.list {
		display: flex;
		flex-direction: column;
		gap: 2px;
		overflow-y: auto;
		min-height: 0;
	}

	.dot {
		width: 6px;
		height: 6px;
		border-radius: var(--radius-pill);
		background: var(--border-strong);
	}
	.dot[data-on='true'] {
		background: var(--accent);
	}

	.foot {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-4);
		padding-top: var(--space-5);
		border-top: 1px solid var(--line);
	}

	.muted {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		color: var(--text-faint);
		font-size: var(--text-xs);
		margin: 0;
	}

	.theme {
		flex: 0 0 auto;
	}
</style>


