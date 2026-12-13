<script lang="ts">
	import '../app.css';
	import SidebarLeft from '#lib/components/SidebarLeft.svelte';
	import SidebarRight from '#lib/components/SidebarRight.svelte';
	import RecentSessionsFlyout from '#lib/components/RecentSessionsFlyout.svelte';
	import SearchOverlay from '#lib/components/SearchOverlay.svelte';
	import { onMount, tick } from 'svelte';
	import { goto } from '$app/navigation';
	import { Bot, MessagesSquare, PanelLeft, PanelRight, Plug, Search, SquarePen } from '@lucide/svelte';

	let { children } = $props();
	let leftOpen = $state(true);
	let rightOpen = $state(false);
	let flyoutOpen = $state(false);
	let searchOpen = $state(false);

	async function startNewChat() {
		await goto('/');
		await tick();
		window.dispatchEvent(new CustomEvent('wor:new-chat'));
	}

	function toggleLeft() {
		leftOpen = !leftOpen;
		localStorage.setItem('wor-left', leftOpen ? '1' : '0');
	}

	function toggleRight() {
		rightOpen = !rightOpen;
		localStorage.setItem('wor-right', rightOpen ? '1' : '0');
	}

	function onWindowKeydown(event: KeyboardEvent) {
		if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
			event.preventDefault();
			searchOpen = !searchOpen;
		}
	}

	onMount(() => {
		leftOpen = localStorage.getItem('wor-left') !== '0';
		rightOpen = localStorage.getItem('wor-right') === '1';
	});
</script>

<svelte:window onkeydown={onWindowKeydown} />

<div class="app">
	<button class="ghost left-toggle" title="ย่อ/ขยายแถบซ้าย" aria-label="ย่อ/ขยายแถบซ้าย" onclick={toggleLeft}>
		<PanelLeft size={16} />
	</button>

	{#if leftOpen}
		<SidebarLeft onCollapse={toggleLeft} onSearch={() => (searchOpen = true)} />
	{:else}
		<aside class="rail">
			<button class="ghost" title="ค้นหา (Ctrl+K)" aria-label="ค้นหา" onclick={() => (searchOpen = true)}><Search size={16} /></button>
			<button class="ghost" title="New chat" aria-label="New chat" onclick={startNewChat}><SquarePen size={16} /></button>
			<button class="ghost" title="Sessions" aria-label="Sessions" onclick={() => (flyoutOpen = !flyoutOpen)}><MessagesSquare size={16} /></button>
			<a class="ghost" title="Agents" href="/agent"><Bot size={16} /></a>
			<a class="ghost" title="Providers" href="/providers"><Plug size={16} /></a>
		</aside>
	{/if}

	<main class="main">
		{@render children()}
	</main>

	{#if rightOpen}
		<SidebarRight onClose={toggleRight} />
	{/if}

	<button
		class="ghost right-toggle"
		title={rightOpen ? 'ย่อแถบขวา' : 'เปิดแผง context'}
		aria-label={rightOpen ? 'ย่อแถบขวา' : 'เปิดแผง context'}
		onclick={toggleRight}
	>
		<PanelRight size={16} />
	</button>

	{#if flyoutOpen}
		<button class="backdrop" aria-label="ปิด" onclick={() => (flyoutOpen = false)}></button>
		<div class="flyout-anchor">
			<RecentSessionsFlyout onClose={() => (flyoutOpen = false)} />
		</div>
	{/if}

	{#if searchOpen}
		<SearchOverlay onClose={() => (searchOpen = false)} />
	{/if}
</div>