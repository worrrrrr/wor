<script lang="ts">
	import { page } from '$app/state';
	import { Trash2 } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { app, removeProject, upsertProject } from '#lib/app-state.svelte';

	const project = $derived(app.projects.find((p) => p.id === page.params.id));

	let name = $state('');
	let root = $state('');
	let agentId = $state<string>('');
	let saved = $state(false);

	$effect(() => {
		if (!project) return;
		name = project.name;
		root = project.root;
		agentId = project.agentId ?? '';
	});

	function save(event: SubmitEvent) {
		event.preventDefault();
		upsertProject({ id: page.params.id, name: name.trim() || 'โปรเจกต์', root: root.trim(), agentId: agentId || null });
		saved = true;
		setTimeout(() => (saved = false), 1500);
	}

	function drop() {
		if (!project) return;
		if (!confirm(`ลบโปรเจกต์ "${project.name}"?`)) return;
		removeProject(project.id);
		void goto('/project');
	}
</script>

{#if !project}
	<div class="page"><p class="muted">ไม่พบโปรเจกต์นี้</p></div>
{:else}
	<form class="page" onsubmit={save}>
		<header>
			<h1>{project.name}</h1>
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
			<span class="k">โฟลเดอร์งาน (path)</span>
			<input bind:value={root} spellcheck="false" placeholder="C:\Users\worrr\Documents\..." />
			<span class="help">ใช้เป็นบริบทให้ agent — เบราว์เซอร์อ่านไฟล์เองไม่ได้</span>
		</label>

		<label class="field">
			<span class="k">agent ที่ใช้</span>
			<select bind:value={agentId}>
				<option value="">— ไม่ระบุ (ใช้ค่าเริ่มต้น) —</option>
				{#each app.agents as a (a.id)}
					<option value={a.id}>{a.name} · {a.model}</option>
				{/each}
			</select>
		</label>

		<footer>
			<a class="btn" href={project.agentId ? `/chat?agent=${project.agentId}` : `/`}>เริ่มแชท</a>
			<button class="btn danger" type="button" onclick={drop}><Trash2 size={14} /> ลบโปรเจกต์</button>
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
	select {
		padding: var(--space-4) var(--space-5);
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-md);
		background: var(--surface-1);
		color: var(--text);
		font: inherit;
		font-size: var(--text-sm);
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
	.muted {
		color: var(--text-faint);
	}
</style>

