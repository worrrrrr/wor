<script lang="ts">
	import { page } from '$app/state';
	import { Trash2 } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { app, removeAgent, upsertAgent } from '#lib/app-state.svelte';

	const agent = $derived(app.agents.find((a) => a.id === page.params.id));

	let name = $state('');
	let model = $state('');
	let instructions = $state('');
	let saved = $state(false);

	const field = 'w-full rounded-md border border-line-strong bg-bg px-2.5 py-2 text-sm text-ink';
	const label = 'grid gap-1.5';
	const key = 'text-xs uppercase tracking-wide text-faint';
	const btn =
		'inline-flex cursor-pointer items-center gap-1.5 rounded-md border border-line-strong bg-raised px-2.5 py-2 text-sm text-ink no-underline hover:bg-hover';
	const danger =
		'inline-flex cursor-pointer items-center gap-1.5 rounded-md border border-transparent bg-danger-soft px-2.5 py-2 text-sm text-danger hover:bg-danger-soft';

	$effect(() => {
		if (!agent) return;
		name = agent.name;
		model = agent.model;
		instructions = agent.instructions;
	});

	function save(event: SubmitEvent) {
		event.preventDefault();
		upsertAgent({
			id: page.params.id,
			name: name.trim() || 'agent',
			model: model.trim() || app.settings.model,
			instructions
		});
		saved = true;
		setTimeout(() => (saved = false), 1500);
	}

	function drop() {
		if (!agent) return;
		if (!confirm(`ลบ agent "${agent.name}"?`)) return;
		removeAgent(agent.id);
		void goto('/agent');
	}
</script>

{#if !agent}
	<div class="p-6"><p class="text-faint">ไม่พบ agent นี้</p></div>
{:else}
	<form class="grid h-full max-w-180 content-start gap-5 overflow-y-auto p-6" onsubmit={save}>
		<header class="flex items-center justify-between">
			<h1 class="text-lg font-semibold">{agent.name}</h1>
			<div class="flex items-center gap-2.5">
				{#if saved}<span class="text-sm text-accent">บันทึกแล้ว</span>{/if}
				<button class={btn} type="submit">บันทึก</button>
			</div>
		</header>

		<label class={label}>
			<span class={key}>ชื่อ</span>
			<input class={field} bind:value={name} />
		</label>

		<label class={label}>
			<span class={key}>โมเดล</span>
			<select class={field} bind:value={model}>
				{#each app.models as m (m)}
					<option value={m}>{m}</option>
				{/each}
				{#if model && !app.models.includes(model)}
					<option value={model}>{model} (ไม่ได้ติดตั้ง)</option>
				{/if}
			</select>
			<span class="text-xs text-faint">
				{#if app.reachable === false}เชื่อมต่อ Ollama ไม่ได้ — ตรวจว่า <code class="rounded-sm bg-raised px-1">ollama serve</code> รันอยู่
				{:else}รายการโมเดลมาจาก Ollama บนเครื่องนี้{/if}
			</span>
		</label>

		<label class={label}>
			<span class={key}>System prompt</span>
			<textarea class="{field} resize-y" rows="8" bind:value={instructions}></textarea>
		</label>

		<footer class="mt-1 flex gap-2">
			<a class={btn} href={`/chat?agent=${agent.id}`}>เริ่มแชทด้วย agent นี้</a>
			<button class={danger} type="button" onclick={drop}><Trash2 size={14} /> ลบ agent</button>
		</footer>
	</form>
{/if}
