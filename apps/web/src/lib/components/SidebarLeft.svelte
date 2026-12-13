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

	const nav = [
		{ icon: MessagesCircle, href: '/chat', label: 'แชท' },
		{ icon: Bot, href: '/agent', label: 'Agents' },
		{ icon: FolderKanban, href: '/project', label: 'โปรเจกต์' }
	];

	const path = $derived(page.url.pathname);

	const railBtn =
		'grid h-9 w-9 place-items-center rounded-md text-muted hover:bg-hover hover:text-ink';
	const railActive = 'bg-accent-soft text-accent hover:bg-accent-soft hover:text-accent';

	function drop(id: string, title: string) {
		if (!confirm(`ลบแชท "${title}"?`)) return;
		deleteChat(id);
		removeChat(id);
	}
</script>

<div class="flex h-full min-h-0 border-r border-line bg-panel">
	<nav class="flex w-13 shrink-0 flex-col items-center gap-1 py-2" aria-label="แถบเครื่องมือ">
		<button
			class="{railBtn} cursor-pointer border-0 bg-transparent"
			type="button"
			title={open ? 'ย่อรายการแชท' : 'ขยายรายการแชท'}
			aria-label={open ? 'ย่อรายการแชท' : 'ขยายรายการแชท'}
			aria-expanded={open}
			onclick={() => (open = !open)}
		>
			<PanelLeft size={18} />
		</button>

		<a class="{railBtn} no-underline" href="/" title="แชทใหม่" aria-label="แชทใหม่">
			<SquarePen size={18} />
		</a>

		<div class="my-1 h-px w-5.5 bg-line"></div>

		{#each nav as item (item.href)}
			<a
				class="{railBtn} no-underline {path.startsWith(item.href) ? railActive : ''}"
				href={item.href}
				title={item.label}
				aria-label={item.label}
				aria-current={path.startsWith(item.href) ? 'page' : undefined}
			>
				<item.icon size={18} />
			</a>
		{/each}

		<div class="flex-1"></div>

		<button
			class="{railBtn} cursor-pointer border-0 bg-transparent"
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
			class="{railBtn} cursor-pointer border-0 bg-transparent"
			type="button"
			title="ตั้งค่า"
			aria-label="ตั้งค่า"
			onclick={() => onSettings?.()}
		>
			<Settings size={18} />
		</button>
	</nav>

	{#if open}
		<aside class="flex w-53 shrink-0 flex-col gap-1 overflow-y-auto p-2" aria-label="แชทที่บันทึกไว้">
			<header class="flex items-center justify-between px-2 py-1 text-xs tracking-wide text-faint uppercase">
				<span>แชท</span>
				<span class="tabular-nums">{app.chats.length}</span>
			</header>

			{#if app.chats.length === 0}
				<p class="m-0 px-2 py-1 text-xs leading-relaxed text-faint break-words [overflow-wrap:anywhere]">
					ส่งข้อความแรกแล้วแชทจะมาอยู่ที่นี่
				</p>
			{:else}
				<ul class="m-0 grid list-none gap-0.5 p-0">
					{#each app.chats as chat (chat.id)}
						<li class="group flex items-center gap-1 rounded-md hover:bg-hover">
							<a
								class="grid min-w-0 flex-1 gap-px px-2 py-1.5 text-sm text-muted no-underline hover:no-underline"
								href={`/chat/${chat.id}`}
								aria-current={path === `/chat/${chat.id}` ? 'page' : undefined}
							>
								<span class="truncate">{chat.title}</span>
								<span class="text-[11px] text-faint">
									{new Date(chat.updatedAt).toLocaleDateString('th-TH')}
								</span>
							</a>
							<button
								class="mr-1 grid h-6 w-6 cursor-pointer place-items-center rounded-sm border-0 bg-transparent text-faint opacity-0 group-hover:opacity-100 hover:bg-danger-soft hover:text-danger"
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

