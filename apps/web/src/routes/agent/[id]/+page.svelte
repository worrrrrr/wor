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
	<div class="page"><p class="muted">ไม่พบ agent นี้</p></div>
{:else}
	<form class="page" onsubmit={save}>
		<header>
			<h1>{agent.name}</h1>
			<div class="actions">
				{#if saved}<span class="ok">บันทึกแล้ว</span>{/if}
				<button class="btn" type="submit">บันทึก</button>
			</div>
		</header>

		<label class="field">
			<span class="k">ชื่อ</span>
			<input bind:value={name} />
		</label>

		<label class="field">
			<span class="k">โมเดล</span>
			<select bind:value={model}>
				{#each app.models as m (m)}
					<option value={m}>{m}</option>
				{/each}
				{#if model && !app.models.includes(model)}
					<option value={model}>{model} (ไม่ได้ติดตั้ง)</option>
				{/if}
			</select>
			<span class="help">
				{#if app.reachable === false}เชื่อมต่อ Ollama ไม่ได้ — ตรวจว่า <code>ollama serve</code> รันอยู่
				{:else}รายการโมเดลมาจาก Ollama บนเครื่องนี้{/if}
			</span>
		</label>

		<label class="field">
			<span class="k">System prompt</span>
			<textarea rows="8" bind:value={instructions}></textarea>
		</label>

		<footer>
			<a class="btn" href={`/chat?agent=${agent.id}`}>เริ่มแชทด้วย agent นี้</a>
			<button class="btn danger" type="button" onclick={drop}><Trash2 size={14} /> ลบ agent</button>
		</footer>
	</form>
{/if}

<style>
	.page {
		padding: var(--space-10);
		overflow-y: auto;
		height: 100%;
		display: grid;
		gap: var(--space-7);
		align-content: start;
		max-width: 720px;
	}
	header {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}
	h1 {
		font-size: var(--text-lg);
	}
	.actions {
		display: flex;
		align-items: center;
		gap: var(--space-5);
	}
	.ok {
		color: var(--accent);
		font-size: var(--text-sm);
	}
	.field {
		display: grid;
		gap: var(--space-3);
	}
	.k {
		font-size: var(--text-xs);
		color: var(--text-faint);
		text-transform: uppercase;
		letter-spacing: 0.04em;
	}
	input,
	select,
	textarea {
		padding: var(--space-4) var(--space-5);
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-md);
		background: var(--surface-1);
		color: var(--text);
		font: inherit;
		font-size: var(--text-sm);
		resize: vertical;
	}
	.help {
		font-size: var(--text-xs);
		color: var(--text-faint);
	}
	footer {
		display: flex;
		gap: var(--space-4);
		margin-top: var(--space-5);
	}
	.danger {
		border-color: transparent;
		background: var(--danger-soft);
		color: var(--danger);
	}
	code {
		font-size: var(--text-2xs);
		padding: 1px 4px;
		border-radius: var(--radius-xs);
		background: var(--surface-3);
	}
	.muted {
		color: var(--text-faint);
	}
</style>
