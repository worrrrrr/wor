<script lang="ts">
	import { FolderKanban, Plus, Trash2 } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { app, removeProject, upsertProject } from '#lib/app-state.svelte';

	function create() {
		const p = upsertProject({ name: 'โปรเจกต์ใหม่' });
		void goto(`/project/${p.id}`);
	}

	function drop(id: string, name: string) {
		if (!confirm(`ลบโปรเจกต์ "${name}"?`)) return;
		removeProject(id);
	}
</script>

<section class="page">
	<header>
		<h1>โปรเจกต์</h1>
		<button class="btn" type="button" onclick={create}><Plus size={14} /> สร้างใหม่</button>
	</header>

	{#if app.projects.length === 0}
		<div class="empty">
			<h2>ยังไม่มีโปรเจกต์</h2>
			<p>โปรเจกต์คือที่รวม "โฟลเดอร์งาน + agent ที่ใช้" ไว้ด้วยกัน</p>
			<div class="examples">
				<button class="chip" type="button" onclick={create}>สร้างโปรเจกต์แรก</button>
			</div>
		</div>
	{:else}
		<ul class="list">
			{#each app.projects as project (project.id)}
				<li class="item">
					<a class="open" href={`/project/${project.id}`}>
						<FolderKanban size={16} />
						<span class="label">{project.name}</span>
						<span class="meta">{project.root || 'ยังไม่ระบุโฟลเดอร์'}</span>
					</a>
					<button
						class="btn ghost"
						type="button"
						title="ลบโปรเจกต์"
						aria-label="ลบโปรเจกต์"
						onclick={() => drop(project.id, project.name)}
					>
						<Trash2 size={14} />
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</section>

<style>
	.page {
		padding: var(--space-10);
		overflow-y: auto;
		height: 100%;
	}
	header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-bottom: var(--section-gap);
	}
	h1 {
		font-size: var(--text-lg);
	}
	.list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		gap: var(--space-2);
		max-width: 760px;
	}
	.item {
		display: flex;
		align-items: center;
		gap: var(--space-3);
	}
	.open {
		flex: 1;
		display: flex;
		align-items: center;
		gap: var(--space-4);
		padding: var(--card-pad);
		border: 1px solid var(--line);
		border-radius: var(--radius-md);
		background: var(--panel);
		color: var(--text);
		text-decoration: none;
	}
	.open:hover {
		background: var(--surface-hover);
		text-decoration: none;
	}
	.label {
		flex: 1;
		min-width: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.meta {
		color: var(--text-faint);
		font-size: var(--text-xs);
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		max-width: 40%;
	}
	.empty {
		max-width: 520px;
		margin: 48px auto;
		text-align: center;
		display: grid;
		gap: var(--space-6);
	}
	.empty h2 {
		font-size: var(--text-md);
	}
	.empty p {
		color: var(--text-muted);
	}
	.chip {
		padding: var(--space-3) var(--space-6);
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-pill);
		background: transparent;
		color: var(--text-muted);
		font-size: var(--text-sm);
		cursor: pointer;
	}
	.chip:hover {
		background: var(--surface-hover);
		color: var(--text);
	}
	.ghost {
		background: transparent;
		border-color: transparent;
		color: var(--text-faint);
		padding: var(--space-4);
	}
	.ghost:hover {
		color: var(--danger);
		background: var(--danger-soft);
	}
</style>
