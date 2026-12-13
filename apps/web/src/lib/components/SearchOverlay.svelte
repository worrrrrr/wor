<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';

	let { onClose } = $props();

	type Session = { id: string; title?: string };

	let query = $state('');
	let sessions = $state<Session[]>([]);
	let activeIndex = $state(0);
	let input: HTMLInputElement;

	async function runSearch(value: string) {
		try {
			const search = value ? `&search=${encodeURIComponent(value)}` : '';
			const response = await fetch(`/api/session?limit=20&order=desc${search}`);
			const payload = await response.json();
			sessions = payload.data ?? [];
			activeIndex = 0;
		} catch {
			sessions = [];
		}
	}

	function onInput() {
		runSearch(query);
	}

	function onKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape') {
			event.preventDefault();
			onClose();
			return;
		}
		if (event.key === 'ArrowDown') {
			event.preventDefault();
			activeIndex = Math.min(activeIndex + 1, sessions.length - 1);
		}
		if (event.key === 'ArrowUp') {
			event.preventDefault();
			activeIndex = Math.max(activeIndex - 1, 0);
		}
		if (event.key === 'Enter' && sessions[activeIndex]) {
			event.preventDefault();
			goto(`/sessions/${sessions[activeIndex].id}`);
			onClose();
		}
	}

	onMount(() => {
		runSearch('');
		input?.focus();
	});
</script>

<button class="search-backdrop" aria-label="ปิด" onclick={onClose}></button>
<div class="search-panel" role="dialog" aria-label="ค้นหา session">
	<input bind:this={input} bind:value={query} oninput={onInput} onkeydown={onKeydown} placeholder="ค้นหา session…" />
	<div class="search-list">
		{#each sessions as session, index (session.id)}
			<button
				class="search-item"
				class:active={index === activeIndex}
				onclick={() => {
					goto(`/sessions/${session.id}`);
					onClose();
				}}
			>
				<span class="flyout-title">{session.title || '(untitled)'}</span>
				<span class="flyout-meta">{session.id}</span>
			</button>
		{:else}
			<p class="muted" style="padding: 10px;">ไม่พบ session</p>
		{/each}
	</div>
</div>