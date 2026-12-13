<script lang="ts">
	import { Plug, Plus, Trash2 } from '@lucide/svelte';
	import { pluginsState, removePlugin, upsertPlugin } from '#lib/app-state.svelte';
	import type { PluginDef } from '#lib/entities';

	let name = $state('');
	let kind = $state<PluginDef['kind']>('ollama');
	let endpoint = $state('');

	const field = 'w-full rounded-md border border-line-strong bg-bg px-2.5 py-2 text-sm text-ink';
	const btn =
		'inline-flex cursor-pointer items-center gap-1.5 rounded-md border border-line-strong bg-raised px-2.5 py-2 text-sm text-ink hover:bg-hover';

	function add(event: SubmitEvent) {
		event.preventDefault();
		if (!name.trim()) return;
		upsertPlugin({ name, kind, endpoint });
		name = '';
		endpoint = '';
	}
</script>

<section class="h-full overflow-y-auto p-6">
	<header class="mb-5">
		<h1 class="text-lg font-semibold">Plugins</h1>
		<p class="mt-1 text-sm text-muted">ปลายทางของโมเดล/เครื่องมือที่แอปนี้ต่อได้ — เก็บในเครื่องนี้</p>
	</header>

	<form class="mb-6 grid max-w-190 gap-2 sm:grid-cols-[1fr_auto]" onsubmit={add}>
		<input class={field} bind:value={name} placeholder="ชื่อ plugin เช่น Ollama local" />
		<select class={field} bind:value={kind}>
			<option value="ollama">ollama</option>
			<option value="http">http</option>
			<option value="mcp">mcp</option>
		</select>
		<input class="{field} sm:col-span-2" bind:value={endpoint} placeholder="endpoint เช่น http://127.0.0.1:11434" spellcheck="false" />
		<button class="{btn} self-start sm:col-span-2" type="submit"><Plus size={14} /> เพิ่ม plugin</button>
	</form>

	{#if pluginsState.items.length === 0}
		<p class="text-sm text-faint">ยังไม่มี plugin</p>
	{:else}
		<ul class="grid max-w-190 list-none gap-0.5 p-0">
			{#each pluginsState.items as plugin (plugin.id)}
				<li class="flex items-center gap-1.5">
					<div class="flex flex-1 items-center gap-2 rounded-md border border-line bg-panel p-3">
						<Plug size={15} class="shrink-0 text-faint" />
						<span class="min-w-0 flex-1 truncate text-sm text-ink">{plugin.name}</span>
						<span class="shrink-0 rounded-sm bg-raised px-1.5 py-0.5 text-[11px] text-faint">{plugin.kind}</span>
						<span class="max-w-40 shrink-0 truncate text-xs text-faint">{plugin.endpoint}</span>
					</div>
					<button
						class="grid h-8 w-8 cursor-pointer place-items-center rounded-md border-0 bg-transparent text-faint hover:bg-danger-soft hover:text-danger"
						type="button"
						title="ลบ plugin"
						aria-label="ลบ plugin"
						onclick={() => confirm(`ลบ plugin "${plugin.name}"?`) && removePlugin(plugin.id)}
					>
						<Trash2 size={14} />
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</section>
