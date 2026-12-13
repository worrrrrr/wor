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

	const field = 'w-full rounded-md border border-line-strong bg-bg px-2.5 py-2 text-sm text-ink';
	const label = 'grid gap-1.5';
	const key = 'text-xs uppercase tracking-wide text-faint';
	const btn =
		'inline-flex cursor-pointer items-center gap-1.5 rounded-md border border-line-strong bg-raised px-2.5 py-2 text-sm text-ink no-underline hover:bg-hover';
	const danger =
		'inline-flex cursor-pointer items-center gap-1.5 rounded-md border border-transparent bg-danger-soft px-2.5 py-2 text-sm text-danger';

	$effect(() => {
		if (!project) return;
		name = project.name;
		root = project.root;
		agentId = project.agentId ?? '';
	});

	function save(event: SubmitEvent) {
		event.preventDefault();
		upsertProject({
			id: page.params.id,
			name: name.trim() || 'โปรเจกต์',
			root: root.trim(),
			agentId: agentId || null
		});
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
	<div class="p-6"><p class="text-faint">ไม่พบโปรเจกต์นี้</p></div>
{:else}
	<form class="grid h-full max-w-180 content-start gap-5 overflow-y-auto p-6" onsubmit={save}>
		<header class="flex items-center justify-between">
			<h1 class="text-lg font-semibold">{project.name}</h1>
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
			<span class={key}>โฟลเดอร์งาน (path)</span>
			<input class={field} bind:value={root} spellcheck="false" placeholder="C:\Users\worrr\Documents\..." />
			<span class="text-xs text-faint">ใช้เป็นบริบทให้ agent — เบราว์เซอร์อ่านไฟล์เองไม่ได้</span>
		</label>

		<label class={label}>
			<span class={key}>agent ที่ใช้</span>
			<select class={field} bind:value={agentId}>
				<option value="">— ไม่ระบุ (ใช้ค่าเริ่มต้น) —</option>
				{#each app.agents as a (a.id)}
					<option value={a.id}>{a.name} · {a.model}</option>
				{/each}
			</select>
		</label>

		<footer class="mt-1 flex gap-2">
			<a class={btn} href={project.agentId ? `/chat?agent=${project.agentId}` : `/`}>เริ่มแชท</a>
			<button class={danger} type="button" onclick={drop}><Trash2 size={14} /> ลบโปรเจกต์</button>
		</footer>
	</form>
{/if}
