<script lang="ts">
	import './layout.css';
	import { onMount } from 'svelte';
	import { PanelLeft, PanelRight } from '@lucide/svelte';
	import SidebarLeft from '#lib/components/SidebarLeft.svelte';
	import SidebarRight from '#lib/components/SidebarRight.svelte';
	import { app, init, patchSettings, toggleTheme } from '#lib/app-state.svelte';
	import { goto } from '$app/navigation';

	function newChat() {
		void goto('/');
	}

	let { children } = $props();

	let leftOpen = $state(true);
	let rightOpen = $state(true);

	onMount(init);
</script>

<div
	class="shell"
	data-left={leftOpen ? 'open' : 'closed'}
	data-right={rightOpen ? 'open' : 'closed'}
>
	{#if leftOpen}
		<SidebarLeft
			models={app.models}
			model={app.settings.model}
			theme={app.theme}
			loading={app.loadingModels}
			onNew={newChat}
			onPickModel={(m) => patchSettings({ model: m })}
			onToggleTheme={toggleTheme}
		/>
	{/if}

	<main class="main">
		{@render children()}
	</main>

	{#if rightOpen}
		<SidebarRight
			settings={app.settings}
			reachable={app.reachable}
			onChange={patchSettings}
		/>
	{/if}
</div>

<!-- toggles are fixed to the viewport: they must not move when a panel opens -->
<button
	class="toggle"
	data-side="left"
	type="button"
	title={leftOpen ? 'ซ่อนแถบซ้าย' : 'เปิดแถบซ้าย'}
	aria-label={leftOpen ? 'ซ่อนแถบซ้าย' : 'เปิดแถบซ้าย'}
	aria-pressed={leftOpen}
	onclick={() => (leftOpen = !leftOpen)}
>
	<PanelLeft size={16} />
</button>

<button
	class="toggle"
	data-side="right"
	type="button"
	title={rightOpen ? 'ซ่อนตั้งค่า' : 'เปิดตั้งค่า'}
	aria-label={rightOpen ? 'ซ่อนตั้งค่า' : 'เปิดตั้งค่า'}
	aria-pressed={rightOpen}
	onclick={() => (rightOpen = !rightOpen)}
>
	<PanelRight size={16} />
</button>


