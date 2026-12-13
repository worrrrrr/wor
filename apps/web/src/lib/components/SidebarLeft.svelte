<script lang="ts">
	import { page } from '$app/state';
	import {
		Bot,
		FolderKanban,
		MessagesCircle,
		Moon,
		PanelLeft,
		Settings,
		SquarePen,
		Sun,
		Trash
	} from '@lucide/svelte';
	import { app, removeChat, toggleTheme } from '#lib/app-state.svelte';
	import { deleteChat } from '#lib/entities';

	let { open = $bindable(true), onSettings }: { open?: boolean; onSettings?: () => void } = $props();

	const navItem = [
		{ icon: MessagesCircle, href: '/chat', label: 'แชท' },
		{ icon: Bot, href: '/agent', label: 'Agents' },
		{ icon: FolderKanban, href: '/project', label: 'โปรเจกต์' }
	];

	const path = $derived(page.url.pathname);

	function drop(id: string, title: string) {
		if (!confirm(`ลบแชท "${title}"?`)) return;
		deleteChat(id);
		removeChat(id);
	}
</script>

<div class="left" data-open={open}>
	<nav class="rail" aria-label="แถบเครื่องมือ">
		<button
			class="rail-btn"
			type="button"
			title={open ? 'ย่อรายการแชท' : 'ขยายรายการแชท'}
			aria-label={open ? 'ย่อรายการแชท' : 'ขยายรายการแชท'}
			aria-expanded={open}
			onclick={() => (open = !open)}
		>
			<PanelLeft size={18} />
		</button>

		<a class="rail-btn" href="/" title="แชทใหม่" aria-label="แชทใหม่">
			<SquarePen size={18} />
		</a>

		<div class="rule"></div>

		{#each navItem as item (item.href)}
			<a
				class="rail-btn"
				href={item.href}
				title={item.label}
				aria-label={item.label}
				aria-current={path.startsWith(item.href) ? 'page' : undefined}
			>
				<item.icon size={18} />
			</a>
		{/each}

		<div class="spacer"></div>

		<button
			class="rail-btn"
			type="button"
			title={app.theme === 'dark' ? 'ธีมสว่าง' : 'ธีมมืด'}
			aria-label="สลับธีม"
			onclick={toggleTheme}
		>
			{#if app.theme === 'dark'}
				<Sun size={18} />
			{:else}
				<Moon size={18} />
			{/if}
		</button>

		<button
			class="rail-btn"
			type="button"
			title="ตั้งค่า"
			aria-label="ตั้งค่า"
			onclick={() => onSettings?.()}
		>
			<Settings size={18} />
		</button>
	</nav>

	{#if open}
		<aside class="list" aria-label="แชทที่บันทึกไว้">
			<header>
				<span>แชท</span>
				<span class="count">{app.chats.length}</span>
			</header>

			{#if app.chats.length === 0}
				<p class="empty">ส่งข้อความแรกแล้วแชทจะมาอยู่ที่นี่</p>
			{:else}
				<ul>
					{#each app.chats as chat (chat.id)}
						<li>
							<a href={`/chat/${chat.id}`} aria-current={path === `/chat/${chat.id}` ? 'page' : undefined}>
								<span class="title">{chat.title}</span>
								<span class="when">{new Date(chat.updatedAt).toLocaleDateString('th-TH')}</span>
							</a>
							<button
								class="del"
								type="button"
								title="ลบแชท"
								aria-label={`ลบ ${chat.title}`}
								onclick={() => drop(chat.id, chat.title)}
							>
								<Trash size={12} />
							</button>
						</li>
					{/each}
				</ul>
			{/if}
		</aside>
	{/if}
</div>

<style>
	.left {
		display: flex;
		height: 100%;
		min-height: 0;
		background: var(--panel);
		border-right: 1px solid var(--line);
	}

	.rail {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: var(--space-2);
		width: var(--rail-w);
		flex: 0 0 var(--rail-w);
		padding: var(--space-4) 0;
	}

	.rail-btn {
		width: 36px;
		height: 36px;
		display: grid;
		place-items: center;
		padding: 0;
		border: 0;
		border-radius: var(--radius-md);
		background: transparent;
		color: var(--text-muted);
		cursor: pointer;
		text-decoration: none;
	}
	.rail-btn:hover {
		background: var(--surface-hover);
		color: var(--text);
		text-decoration: none;
	}
	.rail-btn[aria-current='page'] {
		background: var(--accent-soft);
		color: var(--accent);
	}

	.rule {
		width: 22px;
		height: 1px;
		background: var(--line);
		margin: var(--space-2) 0;
	}
	.spacer {
		flex: 1;
	}

	.list {
		width: 212px;
		flex: 0 0 212px;
		min-height: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
		padding: var(--space-5) var(--space-4);
		overflow-y: auto;
	}
	.list header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0 var(--space-3);
		font-size: var(--text-xs);
		text-transform: uppercase;
		letter-spacing: 0.04em;
		color: var(--text-faint);
	}
	.count {
		font-variant-numeric: tabular-nums;
	}
	.empty {
		margin: 0;
		padding: var(--space-3);
		font-size: var(--text-xs);
		color: var(--text-faint);
		line-height: var(--leading-normal);
	}
	ul {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: 2px;
	}
	li {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		border-radius: var(--radius-md);
	}
	li:hover {
		background: var(--surface-hover);
	}
	li a {
		flex: 1;
		min-width: 0;
		display: grid;
		gap: 1px;
		padding: var(--space-3) var(--space-4);
		color: var(--text-muted);
		text-decoration: none;
	}
	li a[aria-current='page'] {
		color: var(--text);
	}
	li a:hover {
		text-decoration: none;
	}
	.title {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--text-sm);
	}
	.when {
		font-size: var(--text-2xs);
		color: var(--text-faint);
	}
	.del {
		width: 24px;
		height: 24px;
		margin-right: var(--space-2);
		display: grid;
		place-items: center;
		border: 0;
		border-radius: var(--radius-sm);
		background: transparent;
		color: var(--text-faint);
		cursor: pointer;
		opacity: 0;
	}
	li:hover .del {
		opacity: 1;
	}
	.del:hover {
		color: var(--danger);
		background: var(--danger-soft);
	}
</style>

