<script lang="ts">
	import './layout.css';
	import { onMount } from 'svelte';
	import SidebarLeft from '#lib/components/SidebarLeft.svelte';
	import SidebarRight from '#lib/components/SidebarRight.svelte';
	import { init } from '#lib/app-state.svelte';

	let { children } = $props();

	let leftOpen = $state(true);
	let rightOpen = $state(false);
	let max = $state(false);

	onMount(init);

	function openSettings() {
		rightOpen = true;
	}
</script>

<div class="shell" data-right={rightOpen ? 'open' : 'closed'} data-max={max}>
	<SidebarLeft bind:open={leftOpen} onSettings={openSettings} />

	{#if !max}
		<main class="main">
			{@render children()}
		</main>
	{/if}

	<SidebarRight bind:open={rightOpen} bind:max />
</div>
