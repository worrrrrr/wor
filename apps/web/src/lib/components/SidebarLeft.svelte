<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import {
		Bot,
		CircleSlash,
		Ellipsis,
		FolderKanban,
		MessagesCircle,
		Moon,
		PanelLeft,
		Plug,
		Settings,
		SquarePen,
		Sun,
		Trash,
		Wrench
	} from '@lucide/svelte';
	import {
		app,
		pluginsState,
		removeChat,
		setSidebar,
		sidebar,
		skillsState,
		toggleTheme,
		upsertAgent,
		upsertProject
	} from '#lib/app-state.svelte';
	import { deleteChat } from '#lib/entities';

	let { onSettings }: { onSettings?: () => void } = $props();

	// rail entries: each one selects the view shown in the panel (VS Code activity bar)
	const views = $derived([
		{ key: 'chats' as const, icon: MessagesCircle, label: 'แชท', href: '/chat', on: sidebar.showChats },
		{ key: 'agents' as const, icon: Bot, label: 'Agents', href: '/agent', on: sidebar.showAgents },
		{ key: 'projects' as const, icon: FolderKanban, label: 'โปรเจกต์', href: '/project', on: sidebar.showProjects },
		{ key: 'skills' as const, icon: Wrench, label: 'Skills', href: '/skill', on: sidebar.showSkills },
		{ key: 'plugins' as const, icon: Plug, label: 'Plugins', href: '/plugin', on: sidebar.showPlugins }
	]);

	const path = $derived(page.url.pathname);
	const active = $derived(sidebar.view);
	const definition = $derived(views.find((v) => v.key === active));
	let lastView = $state<NonNullable<typeof sidebar.view>>('chats');
	let menu = $state(false);
	let hovered = $state(false);

	const railBtn = 'grid h-10 w-10 shrink-0 cursor-pointer place-items-center rounded-md border-0 bg-transparent text-muted hover:bg-hover hover:text-ink';
	const railOn = 'bg-accent-soft text-accent hover:bg-accent-soft hover:text-accent';
	const rowCls = 'flex items-center gap-2 rounded-md px-2 py-2 text-sm text-muted no-underline hover:bg-hover hover:text-ink hover:no-underline';

	const narrow = $derived(sidebar.autoHide && !hovered);
	const counts = $derived({
		chats: app.chats.length,
		agents: app.agents.length,
		projects: app.projects.length,
		skills: skillsState.items.length,
		plugins: pluginsState.items.length
	});

	/** click the active entry again to collapse, like VS Code */
	function select(view: (typeof views)[number]) {
		if (sidebar.view === view.key) {
			lastView = view.key;
			setSidebar({ view: null });
			return;
		}
		setSidebar({ view: view.key });
		void goto(view.href);
	}

	function togglePanel() {
		if (sidebar.view) {
			lastView = sidebar.view;
			setSidebar({ view: null });
		} else {
			setSidebar({ view: lastView });
		}
	}

	function addNew() {
		switch (sidebar.view) {
			case 'chats':
				void goto('/');
				break;
			case 'agents':
				void goto(`/agent/${upsertAgent({}).id}`);
				break;
			case 'projects':
				void goto(`/project/${upsertProject({ name: 'โปรเจกต์ใหม่' }).id}`);
				break;
			case 'skills':
				void goto('/skill');
				break;
			case 'plugins':
				void goto('/plugin');
				break;
		}
	}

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
	class="relative flex h-full min-h-0 bg-panel"
	onmouseenter={() => (hovered = true)}
	onmouseleave={() => (hovered = false)}
	role="presentation"
>
	<!-- activity rail: always visible, selects the view -->
	<nav
		class="flex shrink-0 flex-col items-center gap-1 border-r border-line py-2 transition-[width,opacity] {menu ? 'overflow-visible' : 'overflow-hidden'} duration-150 {narrow
			? 'w-2 opacity-0'
			: 'w-12'}"
		aria-label="แถบกิจกรรม"
	>
		<button
			class="{railBtn}"
			type="button"
			title={active ? 'ย่อ panel' : 'เปิด panel'}
			aria-label={active ? 'ย่อ panel' : 'เปิด panel'}
			aria-expanded={Boolean(active)}
			onclick={togglePanel}
		>
			<PanelLeft size={18} />
		</button>

		<a class="{railBtn} no-underline" href="/" title="แชทใหม่" aria-label="แชทใหม่">
			<SquarePen size={18} />
		</a>

		<div class="my-1 h-px w-5 bg-line"></div>

		{#each views as view (view.key)}
			{#if view.on}
				<button
					class="{railBtn} {active === view.key ? railOn : ''}"
					type="button"
					title={view.label}
					aria-label={view.label}
					aria-pressed={active === view.key}
					onclick={() => select(view)}
				>
					<view.icon size={18} />
				</button>
			{/if}
		{/each}

		<!-- customise menu, anchored to its own button -->
		<div class="relative">
			<button
				class="{railBtn}"
				type="button"
				title="ปรับแต่ง rail"
				aria-label="ปรับแต่ง rail"
				aria-expanded={menu}
				onclick={(e) => {
					e.stopPropagation();
					menu = !menu;
				}}
			>
				<Ellipsis size={18} />
			</button>

			{#if menu}
				<div
					class="absolute top-11 left-10 z-30 w-51 rounded-lg border border-line-strong bg-raised p-1.5 shadow-lg"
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

		<div class="flex-1"></div>

		<div class="my-1 h-px w-5 bg-line"></div>

		<button
			class="{railBtn}"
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

		<button class="{railBtn}" type="button" title="ตั้งค่า" aria-label="ตั้งค่า" onclick={() => onSettings?.()}>
			<Settings size={18} />
		</button>
	</nav>

	<!-- primary sidebar: shows the selected view only -->
	{#if active && definition}
		<aside
			class="flex shrink-0 flex-col gap-1 overflow-y-auto border-r border-line {sidebar.compact
				? 'w-52 p-1.5'
				: 'w-65 p-2'}"
			aria-label={definition.label}
		>
			<header class="flex items-center justify-between px-2 py-1">
				<span class="text-xs tracking-wide text-faint uppercase">{definition.label}</span>
				<span class="flex items-center gap-1">
					<span class="text-xs text-faint tabular-nums">{counts[active]}</span>
					<button
						class="grid h-6 w-6 cursor-pointer place-items-center rounded-sm border-0 bg-transparent text-faint hover:bg-hover hover:text-ink"
						type="button"
						title="เพิ่ม"
						aria-label="เพิ่ม"
						onclick={addNew}
					>
						<span class="text-sm leading-none">+</span>
					</button>
				</span>
			</header>

			{#if active === 'chats'}
				{#if app.chats.length === 0}
					<p class="m-0 px-2 text-xs leading-relaxed text-faint break-words [overflow-wrap:anywhere]">
						ส่งข้อความแรกแล้วแชทจะมาอยู่ที่นี่
					</p>
				{:else}
					<ul class="m-0 grid list-none gap-0.5 p-0">
						{#each app.chats.slice(0, 30) as chat (chat.id)}
							<li class="group flex items-center gap-1 rounded-md hover:bg-hover">
								<a
									class="min-w-0 flex-1 truncate px-2 py-2 text-sm text-muted no-underline hover:no-underline {path ===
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
			{:else if active === 'agents'}
				{#if app.agents.length === 0}
					<p class="m-0 px-2 text-xs text-faint">ยังไม่มี agent</p>
				{:else}
					{#each app.agents.slice(0, 30) as agent (agent.id)}
						<a class="{rowCls} {path === `/agent/${agent.id}` ? 'bg-accent-soft text-ink' : ''}" href={`/agent/${agent.id}`}>
							<Bot size={13} class="shrink-0" />
							<span class="truncate">{agent.name}</span>
						</a>
					{/each}
				{/if}
			{:else if active === 'projects'}
				{#if app.projects.length === 0}
					<p class="m-0 px-2 text-xs text-faint">ยังไม่มีโปรเจกต์</p>
				{:else}
					{#each app.projects.slice(0, 30) as project (project.id)}
						<a class="{rowCls} {path === `/project/${project.id}` ? 'bg-accent-soft text-ink' : ''}" href={`/project/${project.id}`}>
							<FolderKanban size={13} class="shrink-0" />
							<span class="truncate">{project.name}</span>
						</a>
					{/each}
				{/if}
			{:else if active === 'skills'}
				{#if skillsState.items.length === 0}
					<p class="m-0 px-2 text-xs leading-relaxed text-faint">ยังไม่มี skill — กด + เพื่อเพิ่ม</p>
				{:else}
					{#each skillsState.items.slice(0, 30) as skill (skill.id)}
						<a class="{rowCls}" href="/skill">
							<Wrench size={13} class="shrink-0" />
							<span class="truncate">{skill.name}</span>
						</a>
					{/each}
				{/if}
			{:else if active === 'plugins'}
				{#if pluginsState.items.length === 0}
					<p class="m-0 px-2 text-xs leading-relaxed text-faint">ยังไม่มี plugin — กด + เพื่อเพิ่ม</p>
				{:else}
					{#each pluginsState.items.slice(0, 30) as plugin (plugin.id)}
						<a class="{rowCls}" href="/plugin">
							<Plug size={13} class="shrink-0" />
							<span class="truncate">{plugin.name}</span>
						</a>
					{/each}
				{/if}
			{/if}
		</aside>
	{/if}

</div>

