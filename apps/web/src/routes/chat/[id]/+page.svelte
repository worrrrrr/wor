<script lang="ts">
	import { page } from '$app/state';
	import ChatView from '#lib/components/ChatView.svelte';
	import { app } from '#lib/app-state.svelte';

	const chat = $derived(app.chats.find((c) => c.id === page.params.id));
	const agent = $derived(chat?.agentId ? app.agents.find((a) => a.id === chat.agentId) : null);
</script>

{#key page.params.id}
	<ChatView chatId={page.params.id ?? null} {agent} />
{/key}

