<script lang="ts">
	import { Plus, Search, Trash2, Wrench, X } from '@lucide/svelte';
	import { removeSkill, skillsState, upsertSkill } from '#lib/app-state.svelte';

	let query = $state('');
	let adding = $state(false);
	let name = $state('');
	let detail = $state('');

	const field = 'w-full rounded-md border border-line-strong bg-bg px-2.5 py-2 text-sm text-ink';
	const btn =
		'inline-flex cursor-pointer items-center gap-1.5 rounded-md border border-line-strong bg-raised px-2.5 py-2 text-sm text-ink hover:bg-hover';

	const shown = $derived(
		query.trim()
			? skillsState.items.filter((s) =>
					(s.name + ' ' + s.detail).toLowerCase().includes(query.trim().toLowerCase())
				)
			: skillsState.items
	);

	const when = (ts: number) =>
		new Date(ts).toLocaleDateString('th-TH', { day: 'numeric', month: 'short', year: '2-digit' });

	function add(event: SubmitEvent) {
		event.preventDefault();
		if (!name.trim()) return;
		upsertSkill({ name, detail });
		name = '';
		detail = '';
		adding = false;
	}
</script>

<section class="flex h-full flex-col overflow-hidden">
	<header class="border-b border-line px-6 pt-4">
		<div class="flex items-center justify-between gap-4">
			<div class="flex items-baseline gap-2.5">
				<h1 class="text-xl font-semibold text-ink">Skills</h1>
				<span class="text-sm text-faint">{skillsState.items.length}</span>
			</div>

			<div class="flex items-center gap-2">
				<label class="flex items-center gap-1.5 rounded-md border border-line-strong bg-bg px-2 py-1.5">
					<Search size={14} class="text-faint" />
					<input
						class="w-44 border-0 bg-transparent text-sm text-ink outline-none"
						bind:value={query}
						placeholder="ค้นหา skill"
						aria-label="ค้นหา skill"
					/>
				</label>
				<button class={btn} type="button" onclick={() => (adding = !adding)}>
					<Plus size={14} /> เพิ่ม skill
				</button>
			</div>
		</div>

		<div class="mt-3 flex items-center gap-4 text-sm">
			<span class="border-b-2 border-accent pb-2 font-medium text-ink">
				ทั้งหมด <span class="text-faint">{skillsState.items.length}</span>
			</span>
			<span class="pb-2 text-faint">
				ของฉัน <span>{skillsState.items.filter((s) => s.detail).length}</span>
			</span>
		</div>
	</header>

	{#if adding}
		<form class="grid gap-2 border-b border-line bg-raised/40 px-6 py-4" onsubmit={add}>
			<div class="flex items-center justify-between">
				<span class="text-sm font-medium text-ink">skill ใหม่</span>
				<button
					class="grid h-7 w-7 cursor-pointer place-items-center rounded-md border-0 bg-transparent text-faint hover:bg-hover hover:text-ink"
					type="button"
					title="ปิด"
					aria-label="ปิด"
					onclick={() => (adding = false)}
				>
					<X size={14} />
				</button>
			</div>
			<input class={field} bind:value={name} placeholder="ชื่อ skill เช่น สรุปประชุม" />
			<textarea
				class="{field} resize-y"
				rows="3"
				bind:value={detail}
				placeholder="รายละเอียด / ขั้นตอน / เงื่อนไขที่ควรใช้"
			></textarea>
			<button class="{btn} self-start" type="submit"><Plus size={14} /> บันทึก skill</button>
		</form>
	{/if}

	<div class="min-h-0 flex-1 overflow-y-auto">
		{#if shown.length === 0}
			<div class="mx-auto my-16 grid max-w-130 gap-3 text-center">
				<Wrench size={20} class="mx-auto text-faint" />
				<h2 class="text-base font-medium text-ink">
					{query ? 'ไม่พบ skill ที่ตรงกับคำค้น' : 'ยังไม่มี skill'}
				</h2>
				<p class="text-sm text-muted">
					{query ? 'ลองคำอื่น หรือล้างคำค้น' : 'เพิ่มชุดคำสั่งที่ใช้ซ้ำได้ แล้วมันจะอยู่ใน panel ซ้ายด้วย'}
				</p>
				{#if !query}
					<div class="flex justify-center">
						<button class={btn} type="button" onclick={() => (adding = true)}>
							<Plus size={14} /> สร้าง skill แรก
						</button>
					</div>
				{/if}
			</div>
		{:else}
			<ul class="m-0 list-none p-0">
				{#each shown as skill (skill.id)}
					<li class="group border-b border-line px-6 py-3 hover:bg-hover/40">
						<div class="flex items-start gap-3">
							<div class="min-w-0 flex-1">
								<p class="m-0 text-sm font-medium text-ink">{skill.name}</p>
								{#if skill.detail}
									<p class="m-0 mt-0.5 line-clamp-2 text-xs leading-relaxed text-muted">
										{skill.detail}
									</p>
								{/if}
							</div>
							<div class="flex shrink-0 items-center gap-3 text-xs text-faint">
								<span>ในเครื่อง</span>
								<span>{when(skill.updatedAt)}</span>
								<button
									class="grid h-7 w-7 cursor-pointer place-items-center rounded-md border-0 bg-transparent text-faint opacity-0 group-hover:opacity-100 hover:bg-danger-soft hover:text-danger"
									type="button"
									title="ลบ skill"
									aria-label={`ลบ ${skill.name}`}
									onclick={() => confirm(`ลบ skill "${skill.name}"?`) && removeSkill(skill.id)}
								>
									<Trash2 size={13} />
								</button>
							</div>
						</div>
					</li>
				{/each}
			</ul>
		{/if}
	</div>
</section>
