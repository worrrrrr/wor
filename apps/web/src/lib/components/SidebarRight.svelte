<script lang="ts">
	import { onMount } from 'svelte';
	let { onClose = undefined } = $props();

	type Agent = {
		id: string;
		name: string;
		mode: string;
		providerID: string;
		model: string;
		tools: string[];
	};

	let agents = $state<Agent[]>([]);
	let currentAgentID = $state('');
	let error = $state('');

	const currentAgent = $derived(agents.find((agent) => agent.id === currentAgentID) ?? agents[0]);

	async function reload() {
		const savedID = localStorage.getItem('wor-agent-id') ?? '';
		try {
			const response = await fetch('/api/agents');
			const payload = await response.json();
			agents = payload.data ?? [];
			const exists = agents.some((agent) => agent.id === savedID);
			currentAgentID = exists ? savedID : payload.default;
		} catch (requestError) {
			error = String(requestError);
		}
	}

	onMount(() => {
		reload();
		window.addEventListener('storage', reload);
		window.addEventListener('wor:agent-changed', reload);
		return () => {
			window.removeEventListener('storage', reload);
			window.removeEventListener('wor:agent-changed', reload);
		};
	});
</script>

<aside class="side-right" aria-label="Context panel">
	<div class="side-head" style="padding-right: 40px;">
		<span class="side-title">Context</span>
	</div>

	{#if error}<p class="error">{error}</p>{/if}

	{#if currentAgent}
		<div class="context-card">
			<div class="row" style="justify-content: space-between;">
				<strong>{currentAgent.name}</strong>
				<span class="badge">{currentAgent.mode}</span>
			</div>
			<div class="muted">{currentAgent.providerID} · {currentAgent.model}</div>
		</div>

		<div class="side-sec">Tools ({currentAgent.tools.length})</div>
		<ul class="tool-list">
			{#each currentAgent.tools as toolName (toolName)}
				<li>{toolName}</li>
			{/each}
		</ul>

		<a class="muted" href="/agent">จัดการ agent →</a>
	{:else}
		<p class="muted">ยังไม่มี agent</p>
	{/if}
</aside>