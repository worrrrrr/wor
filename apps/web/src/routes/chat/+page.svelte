<script lang="ts">
	import { MessagesSquare, Trash2 } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { app, removeChat } from '#lib/app-state.svelte';
	import { deleteChat } from '#lib/entities';

	function drop(id: string) {
		if (!confirm('ลบแชทนี้ถาวร?')) return;
		deleteChat(id);
		removeChat(id);
	}

	const when = (ts: number) =>
		new Date(ts).toLocaleString('th-TH', { dateStyle: 'short', timeStyle: 'short' });

	const btn =
		'inline-flex cursor-pointer items-center gap-1.5 rounded-md border border-line-strong bg-raised px-2.5 py-2 text-sm text-ink no-underline hover:bg-hover';
</script>

<section class="h-full overflow-y-auto p-6">
	<header class="mb-5 flex items-center justify-between">
		<h1 class="text-lg font-semibold">แชท</h1>
		<a class={btn} href="/">แชทใหม่</a>
	</header>

	{#if app.chats.length === 0}
		<div class="mx-auto my-12 grid max-w-130 gap-4 text-center">
			<h2 class="text-base font-medium">ยังไม่มีแชท</h2>
			<p class="text-muted">ส่งข้อความแรกแล้วมันจะถูกบันทึกไว้ในเครื่องนี้</p>
			<div class="flex justify-center">
				<a class="rounded-full border border-line-strong px-3 py-1.5 text-sm text-muted no-underline hover:bg-hover hover:text-ink" href="/">เริ่มแชทแรก</a>
			</div>
		</div>
	{:else}
		<ul class="grid max-w-190 list-none gap-0.5 p-0">
			{#each app.chats as chat (chat.id)}
				<li class="flex items-center gap-1.5">
					<button
						class="flex flex-1 cursor-pointer items-center gap-2 rounded-md border border-line bg-panel p-3 text-left text-ink hover:bg-hover"
						type="button"
						onclick={() => goto(`/chat/${chat.id}`)}
					>
						<MessagesSquare size={16} class="shrink-0 text-faint" />
						<span class="min-w-0 flex-1 truncate">{chat.title}</span>
						<span class="shrink-0 text-xs text-faint">{when(chat.updatedAt)}</span>
					</button>
					<button
						class="grid h-8 w-8 cursor-pointer place-items-center rounded-md border-0 bg-transparent text-faint hover:bg-danger-soft hover:text-danger"
						type="button"
						title="ลบแชท"
						aria-label="ลบแชท"
						onclick={() => drop(chat.id)}
					>
						<Trash2 size={14} />
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</section>
