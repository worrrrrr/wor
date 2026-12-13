<script lang="ts">
	import { MessagesSquare, Trash2 } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { app, removeChat } from '#lib/app-state.svelte';
	import { deleteChat } from '#lib/entities';

	function open(id: string) {
		void goto(`/chat/${id}`);
	}

	function drop(id: string) {
		if (!confirm('ลบแชทนี้ถาวร?')) return;
		deleteChat(id);
		removeChat(id);
	}

	function when(ts: number): string {
		return new Date(ts).toLocaleString('th-TH', { dateStyle: 'short', timeStyle: 'short' });
	}
</script>

<section class="page">
	<header>
		<h1>แชท</h1>
		<a class="btn" href="/">แชทใหม่</a>
	</header>

	{#if app.chats.length === 0}
		<div class="empty">
			<h2>ยังไม่มีแชท</h2>
			<p>ส่งข้อความแรกแล้วมันจะถูกบันทึกไว้ในเครื่องนี้</p>
			<div class="examples"><a class="chip" href="/">เริ่มแชทแรก</a></div>
		</div>
	{:else}
		<ul class="list">
			{#each app.chats as chat (chat.id)}
				<li class="row item">
					<button class="open" type="button" onclick={() => open(chat.id)}>
						<MessagesSquare size={16} />
						<span class="label">{chat.title}</span>
						<span class="meta">{when(chat.updatedAt)}</span>
					</button>
					<button
						class="btn ghost"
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
		padding: 0;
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
		cursor: pointer;
		text-align: left;
		font: inherit;
	}
	.open:hover {
		background: var(--surface-hover);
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
	.examples {
		display: flex;
		justify-content: center;
	}
	.chip {
		padding: var(--space-3) var(--space-6);
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-pill);
		color: var(--text-muted);
		text-decoration: none;
		font-size: var(--text-sm);
	}
	.chip:hover {
		background: var(--surface-hover);
		color: var(--text);
		text-decoration: none;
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
