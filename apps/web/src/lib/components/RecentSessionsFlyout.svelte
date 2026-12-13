<script lang="ts">
	import { onMount } from 'svelte';

	let { onClose } = $props();

	type Session = { id: string; title?: string; time?: { updated?: number } };

	let sessions = $state<Session[]>([]);
	let loading = $state(true);
	let error = $state('');

	onMount(async () => {
		try {
			const response = await fetch('/api/session?limit=15&order=desc');
			const payload = await response.json();
			sessions = payload.data ?? [];
		} catch (requestError) {
			error = String(requestError);
		} finally {
			loading = false;
		}
	});
</script>

<div class="flyout" role="dialog" aria-label="รายการ session">
	<div class="flyout-head">
		<span class="side-title">Sessions</span>
		<button class="ghost" aria-label="ปิด" onclick={onClose}>×</button>
	</div>
	{#if loading}<p class="muted">loading…</p>{/if}
	{#if error}<p class="error">{error}</p>{/if}
	<div class="flyout-list">
		{#each sessions as session (session.id)}
			<a class="flyout-item" href={`/sessions/${session.id}`} onclick={onClose}>
				<span class="flyout-title">{session.title || '(untitled)'}</span>
				{#if session.time?.updated}
					<span class="flyout-meta">{new Date(session.time.updated).toLocaleDateString()}</span>
				{/if}
			</a>
		{:else}
			{#if !loading}<p class="muted">ยังไม่มี session</p>{/if}
		{/each}
	</div>
</div>