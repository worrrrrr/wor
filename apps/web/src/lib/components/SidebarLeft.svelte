<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import {
		Bot,
		CircleSlash,
		Ellipsis,
		FolderKanban,
		Plug,
		Wrench,
		MessagesCircle,
		Moon,
		PanelLeft,
		Settings,
		SquarePen,
		Sun,
		Trash
	} from '@lucide/svelte';
	import {
	app,
	pluginsState,
	removeChat,
	setSidebar,
	sidebar,
	skillsState,
	toggleTheme
} from '#lib/app-state.svelte';
	import { deleteChat } from '#lib/entities';

	let { open = $bindable(true), onSettings }: { open?: boolean; onSettings?: () => void } = $props();

	const nav = $derived([
		...(sidebar.showChats ? [{ icon: MessagesCircle, href: '/chat', label: 'แชท' }] : []),
		...(sidebar.showAgents ? [{ icon: Bot, href: '/agent', label: 'Agents' }] : []),
		...(sidebar.showProjects ? [{ icon: FolderKanban, href: '/project', label: 'โปรเจกต์' }] : []),
		...(sidebar.showSkills ? [{ icon: Wrench, href: '/skill', label: 'Skills' }] : []),
		...(sidebar.showPlugins ? [{ icon: Plug, href: '/plugin', label: 'Plugins' }] : [])
	]);

	const path = $derived(page.url.pathname);
	let menu = $state(false);
	let hovered = $state(false);

	const railBtn = 'grid h-9 w-9 shrink-0 place-items-center rounded-md text-muted hover:bg-hover hover:text-ink';
	const railActive = 'bg-accent-soft text-accent hover:bg-accent-soft hover:text-accent';
	const rowCls = 'flex items-center gap-2 rounded-md px-2 py-1.5 text-sm text-muted no-underline hover:bg-hover hover:text-ink hover:no-underline';
	const head = 'flex items-center justify-between px-2 py-1 text-xs tracking-wide text-faint uppercase';

	const narrow = $derived(sidebar.autoHide && !hovered);
	const anySection = $derived(
		sidebar.showChats || sidebar.showProjects || sidebar.showAgents || sidebar.showSkills || sidebar.showPlugins
	);

	function drop(id: string, title: string) {
		if (!confirm(`ลบแชท "${title}"?`)) return;
		deleteChat(id);
		removeChat(id);
	}

	onMount(() => {
		const close = () => (menu = false);
		window.addEventListener('click', close);
		return () => window.removeEventListener('click', close);
	});
</script>

<div
	class="relative flex h-full min-h-0 border-r border-line bg-panel"
	onmouseenter={() => (hovered = true)}
	onmouseleave={() => (hovered = false)}
	role="presentation"
>
	<!-- rail: shrinks to a 8px strip when auto-hide is on and the mouse is away -->
	<nav
		class="flex shrink-0 flex-col items-center gap-1 overflow-hidden py-2 transition-[width,opacity] duration-150 {narrow
			? 'w-2 opacity-0'
			: 'w-13'}"
		aria-label="แถบเครื่องมือ"
	>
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

		<button
			class="{railBtn} cursor-pointer border-0 bg-transparent"
			type="button"
			title="ปรับแต่ง panel"
			aria-label="ปรับแต่ง panel"
			aria-expanded={menu}
			onclick={(e) => {
				e.stopPropagation();
				menu = !menu;
			}}
		>
			<Ellipsis size={18} />
		</button>

		<div class="flex-1"></div>

		<div class="my-1 h-px w-5.5 bg-line"></div>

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
		<aside
			class="flex shrink-0 flex-col gap-1 overflow-y-auto {sidebar.compact ? 'p-1.5' : 'p-2'} {sidebar.compact
				? 'w-44'
				: 'w-53'}"
			aria-label="แชทที่บันทึกไว้"
		>
			<!-- header: brand only -->
			<div class="flex items-center px-1 pb-1">
				<span class="text-sm font-semibold tracking-tight text-ink">wor</span>
			</div>
			{#if sidebar.showChats}
				<div class="mt-0.5 {head}">
					<span>แชท</span>
					<span class="tabular-nums">{app.chats.length}</span>
				</div>
				{#if app.chats.length === 0}
					<p class="m-0 px-2 py-1 text-xs leading-relaxed text-faint break-words [overflow-wrap:anywhere]">
						ส่งข้อความแรกแล้วแชทจะมาอยู่ที่นี่
					</p>
				{:else}
					<ul class="m-0 grid list-none gap-0.5 p-0">
						{#each app.chats.slice(0, 20) as chat (chat.id)}
							<li class="group flex items-center gap-1 rounded-md hover:bg-hover">
								<a
									class="min-w-0 flex-1 truncate px-2 py-1.5 text-sm text-muted no-underline hover:no-underline {path ===
									`/chat/${chat.id}`
										? 'text-ink'
										: ''}"
									href={`/chat/${chat.id}`}
									aria-current={path === `/chat/${chat.id}` ? 'page' : undefined}
								>
									{chat.title}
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
			{/if}

			{#if sidebar.showAgents}
				<div class="mt-2 {head}">
					<span>Agents</span>
					<span class="tabular-nums">{app.agents.length}</span>
				</div>
				{#if app.agents.length === 0}
					<p class="m-0 px-2 text-xs text-faint">ยังไม่มี agent</p>
				{:else}
					{#each app.agents.slice(0, 8) as agent (agent.id)}
						<a class="{rowCls} {path === `/agent/${agent.id}` ? 'bg-accent-soft text-ink' : ''}" href={`/agent/${agent.id}`}>
							<Bot size={13} class="shrink-0" />
							<span class="truncate">{agent.name}</span>
						</a>
					{/each}
				{/if}
			{/if}

			{#if sidebar.showProjects}
				<div class="mt-2 {head}">
					<span>โปรเจกต์</span>
					<span class="tabular-nums">{app.projects.length}</span>
				</div>
				{#if app.projects.length === 0}
					<p class="m-0 px-2 text-xs text-faint">ยังไม่มีโปรเจกต์</p>
				{:else}
					{#each app.projects.slice(0, 8) as project (project.id)}
						<a class="{rowCls} {path === `/project/${project.id}` ? 'bg-accent-soft text-ink' : ''}" href={`/project/${project.id}`}>
							<FolderKanban size={13} class="shrink-0" />
							<span class="truncate">{project.name}</span>
						</a>
					{/each}
				{/if}
			{/if}

			{#if sidebar.showSkills}
				<div class="mt-2 {head}">
					<span>Skills</span>
					<span class="tabular-nums">{skillsState.items.length}</span>
				</div>
				{#if skillsState.items.length === 0}
					<p class="m-0 px-2 text-xs text-faint">ยังไม่มี skill — เพิ่มได้ที่หน้า Skills</p>
				{:else}
					{#each skillsState.items.slice(0, 6) as skill (skill.id)}
						<a class="{rowCls}" href="/skill">
							<Wrench size={13} class="shrink-0" />
							<span class="truncate">{skill.name}</span>
						</a>
					{/each}
				{/if}
				<a class="{rowCls} text-xs" href="/skill">+ เพิ่ม skill</a>
			{/if}

			{#if sidebar.showPlugins}
				<div class="mt-2 {head}">
					<span>Plugins</span>
					<span class="tabular-nums">{pluginsState.items.length}</span>
				</div>
				{#if pluginsState.items.length === 0}
					<p class="m-0 px-2 text-xs text-faint">ยังไม่มี plugin — เพิ่มได้ที่หน้า Plugins</p>
				{:else}
					{#each pluginsState.items.slice(0, 6) as plugin (plugin.id)}
						<a class="{rowCls}" href="/plugin">
							<Plug size={13} class="shrink-0" />
							<span class="truncate">{plugin.name}</span>
						</a>
					{/each}
				{/if}
				<a class="{rowCls} text-xs" href="/plugin">+ เพิ่ม plugin</a>
			{/if}

			{#if !anySection}
				<p class="m-0 px-2 py-2 text-xs leading-relaxed text-faint">
					ทุกอันถูกซ่อน — เปิดกลับได้จากปุ่ม ⋯ ใน rail
				</p>
			{/if}
		</aside>
	{/if}

	{#if menu}
		<!-- opens upward from the trigger at the end of the list -->
		<div
			class="absolute top-56 left-13 z-30 w-51 rounded-lg border border-line-strong bg-raised p-1.5 shadow-lg"
			role="menu"
			tabindex="0"
		>
			<p class="px-2 py-1 text-xs tracking-wide text-faint uppercase">แสดงใน rail</p>
			<button class="flex w-full cursor-pointer items-center justify-between rounded-md px-2 py-1.5 text-left text-sm text-ink hover:bg-hover" type="button" role="menuitemcheckbox" aria-checked={sidebar.showChats} onclick={() => setSidebar({ showChats: !sidebar.showChats })}>
				<span class="flex items-center gap-2"><MessagesCircle size={14} /> แชท</span>
				{#if sidebar.showChats}<span class="text-accent">✓</span>{/if}
			</button>
			<button class="flex w-full cursor-pointer items-center justify-between rounded-md px-2 py-1.5 text-left text-sm text-ink hover:bg-hover" type="button" role="menuitemcheckbox" aria-checked={sidebar.showAgents} onclick={() => setSidebar({ showAgents: !sidebar.showAgents })}>
				<span class="flex items-center gap-2"><Bot size={14} /> Agents</span>
				{#if sidebar.showAgents}<span class="text-accent">✓</span>{/if}
			</button>
			<button class="flex w-full cursor-pointer items-center justify-between rounded-md px-2 py-1.5 text-left text-sm text-ink hover:bg-hover" type="button" role="menuitemcheckbox" aria-checked={sidebar.showProjects} onclick={() => setSidebar({ showProjects: !sidebar.showProjects })}>
				<span class="flex items-center gap-2"><FolderKanban size={14} /> โปรเจกต์</span>
				{#if sidebar.showProjects}<span class="text-accent">✓</span>{/if}
			</button>
			<button class="flex w-full cursor-pointer items-center justify-between rounded-md px-2 py-1.5 text-left text-sm text-ink hover:bg-hover" type="button" role="menuitemcheckbox" aria-checked={sidebar.showSkills} onclick={() => setSidebar({ showSkills: !sidebar.showSkills })}>
				<span class="flex items-center gap-2"><Wrench size={14} /> Skills</span>
				{#if sidebar.showSkills}<span class="text-accent">✓</span>{/if}
			</button>
			<button class="flex w-full cursor-pointer items-center justify-between rounded-md px-2 py-1.5 text-left text-sm text-ink hover:bg-hover" type="button" role="menuitemcheckbox" aria-checked={sidebar.showPlugins} onclick={() => setSidebar({ showPlugins: !sidebar.showPlugins })}>
				<span class="flex items-center gap-2"><Plug size={14} /> Plugins</span>
				{#if sidebar.showPlugins}<span class="text-accent">✓</span>{/if}
			</button>

			<div class="my-1 h-px bg-line"></div>

			<button class="flex w-full cursor-pointer items-center justify-between rounded-md px-2 py-1.5 text-left text-sm text-ink hover:bg-hover" type="button" role="menuitemcheckbox" aria-checked={sidebar.autoHide} onclick={() => setSidebar({ autoHide: !sidebar.autoHide })}>
				<span class="flex items-center gap-2"><PanelLeft size={14} /> ซ่อน rail อัตโนมัติ</span>
				{#if sidebar.autoHide}<span class="text-accent">✓</span>{/if}
			</button>
			<button class="flex w-full cursor-pointer items-center justify-between rounded-md px-2 py-1.5 text-left text-sm text-ink hover:bg-hover" type="button" role="menuitemcheckbox" aria-checked={sidebar.compact} onclick={() => setSidebar({ compact: !sidebar.compact })}>
				<span class="flex items-center gap-2"><CircleSlash size={14} /> แบบกะทัดรัด</span>
				{#if sidebar.compact}<span class="text-accent">✓</span>{/if}
			</button>
			<button class="flex w-full cursor-pointer items-center justify-between rounded-md px-2 py-1.5 text-left text-sm text-ink hover:bg-hover" type="button" role="menuitem" onclick={() => setSidebar({ autoHide: false, compact: false, showChats: true, showAgents: true, showProjects: true, showSkills: true, showPlugins: true })}>
				<span>คืนค่าเริ่มต้น</span>
			</button>
		</div>
	{/if}
</div>









