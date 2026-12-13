<script lang="ts">
	import { Cpu, Link2, Plug, Plus, Search, Server, Trash2 } from '@lucide/svelte';
	import { pluginsState, removePlugin, upsertPlugin } from '#lib/app-state.svelte';
	import type { PluginDef } from '#lib/entities';

	type Preset = { name: string; kind: PluginDef['kind']; endpoint: string; about: string };

	// built-in presets = the endpoints this machine already has
	const presets: Preset[] = [
		{
			name: 'Ollama (local)',
			kind: 'ollama',
			endpoint: 'http://127.0.0.1:11434',
			about: 'โมเดลในเครื่องผ่าน Ollama API — เร็ว ไม่ต้องมีคีย์ และข้อมูลไม่ออกจากเครื่อง'
		},
		{
			name: 'Ollama OpenAI-compatible',
			kind: 'http',
			endpoint: 'http://127.0.0.1:11434/v1',
			about: 'ใช้ Ollama ผ่าน endpoint แบบ OpenAI (มี /v1) สำหรับเครื่องมือที่ต้องการรูปแบบนั้น'
		},
		{
			name: 'DeepSeek API',
			kind: 'http',
			endpoint: 'https://api.deepseek.com/v1',
			about: 'โมเดลบน cloud — ตอบเร็วและเก่งกว่าโมเดลเล็กในเครื่อง แต่ต้องมี API key'
		}
	];

	let tab = $state<'all' | 'installed' | 'available'>('all');
	let query = $state('');
	let kind = $state<'all' | PluginDef['kind']>('all');
	let adding = $state(false);
	let name = $state('');
	let endpoint = $state('');
	let newKind = $state<PluginDef['kind']>('ollama');

	const field = 'w-full rounded-md border border-line-strong bg-bg px-2.5 py-2 text-sm text-ink';
	const btn =
		'inline-flex cursor-pointer items-center gap-1.5 rounded-md border border-line-strong bg-raised px-2.5 py-2 text-sm text-ink hover:bg-hover';
	const chip = 'cursor-pointer rounded-full border px-2.5 py-1 text-xs';

	const installed = $derived(pluginsState.items);
	const kindIcon = { ollama: Cpu, http: Link2, mcp: Server } as const;

	const match = (text: string) =>
		!query.trim() || text.toLowerCase().includes(query.trim().toLowerCase());

	const shownInstalled = $derived(
		installed.filter(
			(p) => (kind === 'all' || p.kind === kind) && match(p.name + ' ' + p.endpoint)
		)
	);

	const shownPresets = $derived(
		presets
			.filter((p) => !installed.some((i) => i.endpoint === p.endpoint && i.name === p.name))
			.filter((p) => (kind === 'all' || p.kind === kind) && match(p.name + ' ' + p.about))
			.filter(() => tab !== 'installed')
	);

	const showInstalled = $derived(tab !== 'available');

	function add(event: SubmitEvent) {
		event.preventDefault();
		if (!name.trim()) return;
		upsertPlugin({ name, kind: newKind, endpoint });
		name = '';
		endpoint = '';
		adding = false;
	}
</script>

<section class="flex h-full flex-col overflow-hidden">
	<header class="border-b border-line px-6 pt-4">
		<div class="flex items-center justify-between gap-4">
			<div class="flex items-baseline gap-2">
				<h1 class="text-xl font-semibold text-ink">Plugins</h1>
				<span class="text-sm text-faint">{installed.length}</span>
				<span class="rounded-full border border-line-strong px-2 py-0.5 text-[11px] text-faint">alpha</span>
			</div>
			<div class="flex items-center gap-2">
				<button class={btn} type="button" onclick={() => (adding = !adding)}>
					<Plus size={14} /> เพิ่ม plugin
				</button>
				<span class="grid h-8 w-8 place-items-center rounded-md text-faint">⋯</span>
			</div>
		</div>

		<div class="mt-3 flex flex-wrap items-center gap-2">
			{#each [{ key: 'all', label: 'ทั้งหมด' }, { key: 'installed', label: 'ติดตั้งแล้ว' }, { key: 'available', label: 'ยังไม่ติดตั้ง' }] as t (t.key)}
				<button
					class="{chip} {tab === t.key
						? 'border-transparent bg-accent-soft text-ink'
						: 'border-line-strong bg-transparent text-muted hover:bg-hover'}"
					type="button"
					onclick={() => (tab = t.key as typeof tab)}
				>
					{t.label}{#if t.key === 'installed'}
						<span class="ml-1 text-faint">{installed.length}</span>
					{/if}
				</button>
			{/each}

			<label class="ml-2 flex min-w-60 flex-1 items-center gap-2 rounded-md border border-line-strong bg-bg px-2.5 py-1.5">
				<Search size={14} class="text-faint" />
				<input
					class="w-full border-0 bg-transparent text-sm text-ink outline-none"
					bind:value={query}
					placeholder="ค้นหา plugin"
					aria-label="ค้นหา plugin"
				/>
			</label>
		</div>

		<div class="mt-3 flex flex-wrap items-center gap-2 pb-3 text-sm">
			{#each [{ key: 'all', label: 'ทั้งหมด' }, { key: 'ollama', label: 'Ollama' }, { key: 'http', label: 'HTTP / OpenAI' }, { key: 'mcp', label: 'MCP' }] as k (k.key)}
				<button
					class="{chip} {kind === k.key
						? 'border-accent text-accent'
						: 'border-transparent text-muted hover:text-ink'}"
					type="button"
					onclick={() => (kind = k.key as typeof kind)}
				>
					{k.label}
				</button>
			{/each}
		</div>
	</header>

	{#if adding}
		<form class="grid gap-2 border-b border-line bg-raised/40 px-6 py-4" onsubmit={add}>
			<div class="grid gap-2 sm:grid-cols-[1fr_auto]">
				<input class={field} bind:value={name} placeholder="ชื่อ plugin" />
				<select class={field} bind:value={newKind}>
					<option value="ollama">ollama</option>
					<option value="http">http</option>
					<option value="mcp">mcp</option>
				</select>
			</div>
			<input class={field} bind:value={endpoint} placeholder="endpoint เช่น http://127.0.0.1:11434" spellcheck="false" />
			<button class="{btn} self-start" type="submit"><Plus size={14} /> เพิ่ม plugin</button>
		</form>
	{/if}

	<div class="min-h-0 flex-1 overflow-y-auto px-6 py-4">
		{#if showInstalled && shownInstalled.length > 0}
			<p class="mb-2 text-xs tracking-wide text-faint uppercase">
				ติดตั้งแล้ว · {shownInstalled.length}
			</p>
			<div class="mb-6 grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
				{#each shownInstalled as plugin (plugin.id)}
					{@const Icon = kindIcon[plugin.kind]}
					<article class="flex flex-col overflow-hidden rounded-lg border border-line bg-panel">
						<div class="grid h-24 place-items-center bg-raised">
							<Icon size={26} class="text-accent" />
						</div>
						<div class="flex flex-1 flex-col gap-1.5 p-3">
							<div class="flex items-center justify-between gap-2">
								<h2 class="m-0 truncate text-sm font-medium text-ink">{plugin.name}</h2>
								<span class="shrink-0 rounded-sm bg-raised px-1.5 py-0.5 text-[11px] text-faint">{plugin.kind}</span>
							</div>
							<p class="m-0 truncate text-xs text-faint">{plugin.endpoint || 'ยังไม่ระบุ endpoint'}</p>
							<div class="mt-auto flex items-center justify-between pt-2">
								<span class="text-[11px] text-faint">ในเครื่องนี้</span>
								<button
									class="inline-flex cursor-pointer items-center gap-1 rounded-md border border-transparent bg-danger-soft px-2 py-1 text-xs text-danger"
									type="button"
									onclick={() => confirm(`ลบ plugin "${plugin.name}"?`) && removePlugin(plugin.id)}
								>
									<Trash2 size={12} /> ลบ
								</button>
							</div>
						</div>
					</article>
				{/each}
			</div>
		{/if}

		{#if shownPresets.length > 0}
			<p class="mb-2 text-xs tracking-wide text-faint uppercase">
				แนะนำ · endpoint ที่เครื่องนี้ใช้ได้
			</p>
			<div class="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
				{#each shownPresets as preset (preset.name)}
					{@const Icon = kindIcon[preset.kind]}
					<article class="flex flex-col overflow-hidden rounded-lg border border-line bg-panel">
						<div class="grid h-24 place-items-center bg-raised">
							<Icon size={26} class="text-muted" />
						</div>
						<div class="flex flex-1 flex-col gap-1.5 p-3">
							<div class="flex items-center justify-between gap-2">
								<h2 class="m-0 truncate text-sm font-medium text-ink">{preset.name}</h2>
								<span class="shrink-0 rounded-sm bg-raised px-1.5 py-0.5 text-[11px] text-faint">{preset.kind}</span>
							</div>
							<p class="m-0 line-clamp-3 text-xs leading-relaxed text-muted">{preset.about}</p>
							<p class="m-0 truncate text-[11px] text-faint">{preset.endpoint}</p>
							<div class="mt-auto flex justify-end pt-2">
								<button
									class={btn}
									type="button"
									onclick={() => upsertPlugin({ name: preset.name, kind: preset.kind, endpoint: preset.endpoint })}
								>
									<Plug size={13} /> ติดตั้ง
								</button>
							</div>
						</div>
					</article>
				{/each}
			</div>
		{/if}

		{#if (!showInstalled || shownInstalled.length === 0) && shownPresets.length === 0}
			<div class="mx-auto my-16 grid max-w-130 gap-3 text-center">
				<Plug size={20} class="mx-auto text-faint" />
				<h2 class="text-base font-medium text-ink">ไม่มีอะไรให้แสดง</h2>
				<p class="text-sm text-muted">ลองล้างคำค้นหรือเปลี่ยนหมวด หรือเพิ่ม plugin เองด้วยปุ่มด้านบน</p>
			</div>
		{/if}
	</div>
</section>
