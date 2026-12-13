<script lang="ts">
	import { Plus, Trash2, Wrench } from '@lucide/svelte';
	import { removeSkill, skillsState, upsertSkill } from '#lib/app-state.svelte';

	let name = $state('');
	let detail = $state('');

	const field = 'w-full rounded-md border border-line-strong bg-bg px-2.5 py-2 text-sm text-ink';
	const btn =
		'inline-flex cursor-pointer items-center gap-1.5 rounded-md border border-line-strong bg-raised px-2.5 py-2 text-sm text-ink hover:bg-hover';

	function add(event: SubmitEvent) {
		event.preventDefault();
		if (!name.trim()) return;
		upsertSkill({ name, detail });
		name = '';
		detail = '';
	}
</script>

<section class="h-full overflow-y-auto p-6">
	<header class="mb-5">
		<h1 class="text-lg font-semibold">Skills</h1>
		<p class="mt-1 text-sm text-muted">ชุดคำสั่ง/วิธีทำงานที่ใช้ซ้ำได้ — เก็บในเครื่องนี้</p>
	</header>

	<form class="mb-6 grid max-w-190 gap-2" onsubmit={add}>
		<input class={field} bind:value={name} placeholder="ชื่อ skill เช่น สรุปประชุม" />
		<textarea class="{field} resize-y" rows="3" bind:value={detail} placeholder="รายละเอียด / ขั้นตอน"></textarea>
		<button class="{btn} self-start" type="submit"><Plus size={14} /> เพิ่ม skill</button>
	</form>

	{#if skillsState.items.length === 0}
		<p class="text-sm text-faint">ยังไม่มี skill</p>
	{:else}
		<ul class="grid max-w-190 list-none gap-0.5 p-0">
			{#each skillsState.items as skill (skill.id)}
				<li class="flex items-start gap-1.5">
					<div class="flex flex-1 items-start gap-2 rounded-md border border-line bg-panel p-3">
						<Wrench size={15} class="mt-0.5 shrink-0 text-faint" />
						<div class="min-w-0">
							<p class="m-0 text-sm text-ink">{skill.name}</p>
							{#if skill.detail}
								<p class="m-0 mt-0.5 text-xs whitespace-pre-wrap text-muted">{skill.detail}</p>
							{/if}
						</div>
					</div>
					<button
						class="grid h-8 w-8 cursor-pointer place-items-center rounded-md border-0 bg-transparent text-faint hover:bg-danger-soft hover:text-danger"
						type="button"
						title="ลบ skill"
						aria-label="ลบ skill"
						onclick={() => confirm(`ลบ skill "${skill.name}"?`) && removeSkill(skill.id)}
					>
						<Trash2 size={14} />
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</section>
