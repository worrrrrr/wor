<script lang="ts">
	import { page } from '$app/state';
	import ChatView from '#lib/components/ChatView.svelte';
	import { app } from '#lib/app-state.svelte';

	const agentId = $derived(page.url.searchParams.get('agent'));
	const agent = $derived(agentId ? (app.agents.find((a) => a.id === agentId) ?? null) : null);
</script>

{#key page.url.search}
	<ChatView chatId={null} {agent} />
{/key}
