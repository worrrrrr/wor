<script lang="ts">
	import ChatView from '#lib/components/ChatView.svelte';
	import { app } from '#lib/app-state.svelte';
</script>

{#key app.chatKey}
	<ChatView settings={app.settings} />
{/key}
