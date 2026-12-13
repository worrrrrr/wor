<script lang="ts">
	import { Bot, Plus, Trash2 } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { app, removeAgent, upsertAgent } from '#lib/app-state.svelte';

	const btn =
		'inline-flex cursor-pointer items-center gap-1.5 rounded-md border border-line-strong bg-raised px-2.5 py-2 text-sm text-ink no-underline hover:bg-hover';

	function create() {
		const a = upsertAgent({});
		void goto(`/agent/${a.id}`);
	}

	function drop(id: string, name: string) {
		if (!confirm(`ลบ agent "${name}"?`)) return;
		removeAgent(id);
	}
</script>

<section class="h-full overflow-y-auto p-6">
	<header class="mb-5 flex items-center justify-between">
		<h1 class="text-lg font-semibold">Agents</h1>
		<button class={btn} type="button" onclick={create}><Plus size={14} /> สร้างใหม่</button>
	</header>

	{#if app.agents.length === 0}
		<div class="mx-auto my-12 grid max-w-130 gap-4 text-center">
			<h2 class="text-base font-medium">ยังไม่มี agent</h2>
			<p class="text-muted">agent = ชุดคำสั่ง (system prompt) + โมเดล ที่ใช้ซ้ำได้ในหลายแชท</p>
			<div class="flex justify-center">
				<button
					class="cursor-pointer rounded-full border border-line-strong bg-transparent px-3 py-1.5 text-sm text-muted hover:bg-hover hover:text-ink"
					type="button"
					onclick={create}
				>
					สร้าง agent แรก
				</button>
			</div>
		</div>
	{:else}
		<ul class="grid max-w-190 list-none gap-0.5 p-0">
			{#each app.agents as agent (agent.id)}
				<li class="flex items-center gap-1.5">
					<a
						class="flex flex-1 items-center gap-2 rounded-md border border-line bg-panel p-3 text-ink no-underline hover:bg-hover hover:no-underline"
						href={`/agent/${agent.id}`}
					>
						<Bot size={16} class="shrink-0 text-faint" />
						<span class="min-w-0 flex-1 truncate">{agent.name}</span>
						<span class="shrink-0 text-xs text-faint">{agent.model}</span>
					</a>
					<button
						class="grid h-8 w-8 cursor-pointer place-items-center rounded-md border-0 bg-transparent text-faint hover:bg-danger-soft hover:text-danger"
						type="button"
						title="ลบ agent"
						aria-label="ลบ agent"
						onclick={() => drop(agent.id, agent.name)}
					>
						<Trash2 size={14} />
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</section>
