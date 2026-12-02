<script lang="ts">
	import { onMount } from 'svelte';
	import {
		api,
		errorText,
		eventConversationId,
		parseAppEvent,
		roleLabel,
		type Agent,
		type Conversation,
		type Message,
		type ProviderKind
	} from '../lib/api';

	let agents = $state<Agent[]>([]);
	let conversations = $state<Conversation[]>([]);
	let messages = $state<Message[]>([]);

	let selectedAgentId = $state<string | null>(null);
	let selectedConversationId = $state<string | null>(null);

	let agentName = $state('');
	let conversationTitle = $state('');
	let messageInput = $state('');

	let status = $state('Loading…');
	let running = $state(false);
	let streaming = $state('');
	let showSettings = $state(false);

	let providerKind = $state<ProviderKind>('demo');
	let baseUrl = $state('');
	let model = $state('');

	let eventSource: EventSource | null = null;
	let chatScroll: HTMLDivElement | undefined = $state();

	const providerLabel = $derived(
		providerKind === 'demo' ? 'demo' : `open-ai-compatible · ${model || '(no model)'}`
	);
	const selectedAgent = $derived(agents.find((agent) => agent.id === selectedAgentId) ?? null);
	const selectedConversation = $derived(
		conversations.find((conversation) => conversation.id === selectedConversationId) ?? null
	);

	onMount(() => {
		void bootstrap();
		return () => closeStream();
	});

	async function bootstrap() {
		try {
			const settings = await api.getSettings();
			providerKind = settings.provider.kind;
			baseUrl = settings.provider.base_url ?? '';
			model = settings.provider.model ?? '';
			await loadAgents();
			status = agents.length ? 'Ready' : 'Create an agent to begin';
		} catch (error) {
			status = errorText(error);
		}
	}

	function closeStream() {
		eventSource?.close();
		eventSource = null;
	}

	function openStream(conversationId: string) {
		closeStream();
		const source = new EventSource(`/api/conversations/${conversationId}/events`);
		source.addEventListener('app_event', (raw) => {
			const parsed = parseAppEvent((raw as MessageEvent).data);
			if (!parsed || eventConversationId(parsed) !== conversationId) return;
			if (parsed.type === 'assistant_delta') {
				streaming += String(parsed.delta ?? '');
				scrollChat();
			}
		});
		eventSource = source;
	}

	function scrollChat() {
		queueMicrotask(() => {
			if (chatScroll) chatScroll.scrollTop = chatScroll.scrollHeight;
		});
	}

	async function loadAgents() {
		agents = await api.listAgents();
		if (!agents.some((agent) => agent.id === selectedAgentId)) {
			selectedAgentId = agents[0]?.id ?? null;
		}
		if (selectedAgentId) {
			await loadConversations(selectedAgentId);
		} else {
			conversations = [];
			messages = [];
			selectedConversationId = null;
			closeStream();
		}
	}

	async function loadConversations(agentId: string) {
		conversations = await api.listConversations(agentId);
		const next = conversations[0]?.id ?? null;
		if (next) {
			await selectConversation(next);
		} else {
			selectedConversationId = null;
			messages = [];
			streaming = '';
			closeStream();
		}
	}

	async function selectAgent(agentId: string) {
		selectedAgentId = agentId;
		status = 'Loading conversations…';
		try {
			await loadConversations(agentId);
			status = 'Ready';
		} catch (error) {
			status = errorText(error);
		}
	}

	async function selectConversation(conversationId: string) {
		selectedConversationId = conversationId;
		streaming = '';
		try {
			messages = await api.listMessages(conversationId);
			openStream(conversationId);
			scrollChat();
			status = 'Ready';
		} catch (error) {
			status = errorText(error);
		}
	}

	async function createAgent() {
		const name = agentName.trim();
		if (!name) {
			status = 'Agent name cannot be empty';
			return;
		}
		try {
			const agent = await api.createAgent(name);
			agentName = '';
			await loadAgents();
			await selectAgent(agent.id);
			status = `Created agent ${agent.name}`;
		} catch (error) {
			status = errorText(error);
		}
	}

	async function createConversation() {
		if (!selectedAgentId) {
			status = 'Select an agent first';
			return;
		}
		const title = conversationTitle.trim();
		if (!title) {
			status = 'Conversation title cannot be empty';
			return;
		}
		try {
			const conversation = await api.createConversation(selectedAgentId, title);
			conversationTitle = '';
			conversations = await api.listConversations(selectedAgentId);
			await selectConversation(conversation.id);
			status = `Created conversation ${conversation.title}`;
		} catch (error) {
			status = errorText(error);
		}
	}

	async function sendMessage() {
		if (running || !selectedConversationId) return;
		const content = messageInput.trim();
		if (!content) {
			status = 'Message cannot be empty';
			return;
		}
		const conversationId = selectedConversationId;
		running = true;
		streaming = '';
		status = 'Waiting for the model…';
		try {
			await api.appendMessage(conversationId, 'user', content);
			messageInput = '';
			messages = await api.listMessages(conversationId);
			scrollChat();
			await api.runConversation(conversationId);
			messages = await api.listMessages(conversationId);
			streaming = '';
			scrollChat();
			status = 'Reply received';
		} catch (error) {
			status = errorText(error);
		} finally {
			running = false;
		}
	}

	function onMessageKeydown(event: KeyboardEvent) {
		if (event.key === 'Enter' && !event.shiftKey) {
			event.preventDefault();
			void sendMessage();
		}
	}

	function onProviderChange() {
		if (providerKind === 'open_ai_compatible') {
			if (!baseUrl.trim()) baseUrl = 'http://127.0.0.1:11434/v1';
			if (!model.trim()) model = 'lfm3:1.7b';
		}
	}

	async function saveSettings() {
		try {
			const settings = await api.updateSettings({
				provider: {
					kind: providerKind,
					base_url: baseUrl.trim() || null,
					model: model.trim() || null
				}
			});
			providerKind = settings.provider.kind;
			baseUrl = settings.provider.base_url ?? '';
			model = settings.provider.model ?? '';
			status = `Provider: ${providerLabel}`;
		} catch (error) {
			status = errorText(error);
		}
	}

	function timeLabel(timestamp: number): string {
		if (!timestamp) return '';
		return new Date(timestamp).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
	}
</script>

<svelte:head>
	<title>WOR Workbench</title>
	<meta
		name="description"
		content="WOR AI Agent Workbench — agents, conversations, and local models."
	/>
</svelte:head>

<div class="shell">
	<header class="topbar">
		<div class="brand">
			<span class="mark">W</span>
			<div>
				<strong>WOR Workbench</strong>
				<span class="muted">agents · conversations · local models</span>
			</div>
		</div>

		<div class="provider">
			<span class="pill">{providerLabel}</span>
			<button
				class="ghost"
				aria-expanded={showSettings}
				onclick={() => (showSettings = !showSettings)}
			>
				{showSettings ? 'Hide settings' : 'Provider settings'}
			</button>
		</div>
	</header>

	{#if showSettings}
		<section class="settings" aria-label="Provider settings">
			<label>
				<span>Provider</span>
				<select bind:value={providerKind} onchange={onProviderChange}>
					<option value="demo">Demo (no credentials)</option>
					<option value="open_ai_compatible">OpenAI-compatible</option>
				</select>
			</label>
			<label>
				<span>Base URL</span>
				<input bind:value={baseUrl} placeholder="http://127.0.0.1:11434/v1" />
			</label>
			<label>
				<span>Model</span>
				<input bind:value={model} placeholder="lfm3:1.7b" />
			</label>
			<button onclick={saveSettings}>Save settings</button>
			<p class="hint">Remote keys are read from <code>WOR_API_KEY</code> on the server.</p>
		</section>
	{/if}

	<div class="workspace">
		<aside class="panel agents" aria-label="Agents">
			<div class="panel-head">
				<h2>Agents</h2>
				<span class="count">{agents.length}</span>
			</div>
			<div class="list">
				{#each agents as agent (agent.id)}
					<button
						class="row"
						class:selected={agent.id === selectedAgentId}
						aria-pressed={agent.id === selectedAgentId}
						onclick={() => selectAgent(agent.id)}
					>
						<span class="row-title">{agent.name}</span>
					</button>
				{:else}
					<p class="empty">No agents yet. Create one below.</p>
				{/each}
			</div>
			<form
				class="inline-create"
				onsubmit={(event) => {
					event.preventDefault();
					void createAgent();
				}}
			>
				<input bind:value={agentName} placeholder="New agent name" aria-label="New agent name" />
				<button type="submit" aria-label="Create agent">+</button>
			</form>
		</aside>

		<aside class="panel conversations" aria-label="Conversations">
			<div class="panel-head">
				<h2>Conversations</h2>
				<span class="count">{conversations.length}</span>
			</div>
			<div class="list">
				{#each conversations as conversation (conversation.id)}
					<button
						class="row"
						class:selected={conversation.id === selectedConversationId}
						aria-pressed={conversation.id === selectedConversationId}
						onclick={() => selectConversation(conversation.id)}
					>
						<span class="row-title">{conversation.title}</span>
					</button>
				{:else}
					<p class="empty">No conversations for this agent.</p>
				{/each}
			</div>
			<form
				class="inline-create"
				onsubmit={(event) => {
					event.preventDefault();
					void createConversation();
				}}
			>
				<input
					bind:value={conversationTitle}
					placeholder="New conversation"
					aria-label="New conversation title"
				/>
				<button type="submit" aria-label="Create conversation">+</button>
			</form>
		</aside>

		<main class="panel chat" aria-label="Chat">
			<div class="panel-head chat-head">
				<div>
					<h2>{selectedConversation?.title ?? 'Chat'}</h2>
					<span class="muted">{selectedAgent ? selectedAgent.name : 'No agent selected'}</span>
				</div>
				{#if running}
					<span class="running">thinking…</span>
				{/if}
			</div>

			<div class="messages" bind:this={chatScroll}>
				{#each messages as message (message.id)}
					<article class="message" class:user={message.role === 'user'}>
						<header>
							<strong>{roleLabel(message.role)}</strong>
							<time>{timeLabel(message.created_at)}</time>
						</header>
						<p>{message.content}</p>
					</article>
				{:else}
					{#if !streaming}
						<p class="empty chat-empty">
							No messages yet. Select a conversation or create one, then write below.
						</p>
					{/if}
				{/each}
				{#if streaming}
					<article class="message streaming">
						<header><strong>Assistant</strong><span class="muted">streaming</span></header>
						<p>{streaming}<span class="caret">▌</span></p>
					</article>
				{/if}
			</div>

			<form
				class="composer"
				onsubmit={(event) => {
					event.preventDefault();
					void sendMessage();
				}}
			>
				<textarea
					bind:value={messageInput}
					onkeydown={onMessageKeydown}
					placeholder={selectedConversationId
						? 'Write a message… (Enter sends, Shift+Enter adds a line)'
						: 'Select or create a conversation first'}
					disabled={!selectedConversationId || running}
					rows="2"
					aria-label="Message"></textarea>
				<button type="submit" disabled={!selectedConversationId || running}>Send</button>
			</form>

			<footer class="status" aria-live="polite">{status}</footer>
		</main>
	</div>
</div>

<style>
	.shell {
		min-height: 100vh;
		display: flex;
		flex-direction: column;
	}

	.topbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		padding: 0.85rem 1.25rem;
		background: #12161f;
		border-bottom: 1px solid #232a38;
	}

	.brand {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.mark {
		display: grid;
		place-items: center;
		width: 2.1rem;
		height: 2.1rem;
		border-radius: 0.6rem;
		background: linear-gradient(135deg, #7aa2f7, #4f6ddb);
		color: #0b0e14;
		font-weight: 800;
	}

	.brand strong {
		display: block;
		letter-spacing: 0.01em;
	}

	.muted {
		color: #8b94a7;
		font-size: 0.8rem;
	}

	.provider {
		display: flex;
		align-items: center;
		gap: 0.6rem;
	}

	.pill {
		padding: 0.25rem 0.6rem;
		border-radius: 999px;
		border: 1px solid #2a3345;
		background: #171c27;
		font-size: 0.78rem;
		color: #a9b4c7;
	}

	button {
		cursor: pointer;
		border-radius: 0.5rem;
		border: 1px solid #2c3547;
		background: #1b2130;
		color: #e6e9ef;
		padding: 0.45rem 0.8rem;
	}

	button:hover:not(:disabled) {
		border-color: #4f6ddb;
	}

	button:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.ghost {
		background: transparent;
		font-size: 0.8rem;
	}

	.settings {
		display: flex;
		flex-wrap: wrap;
		align-items: end;
		gap: 0.85rem;
		padding: 0.9rem 1.25rem;
		border-bottom: 1px solid #232a38;
		background: #141925;
	}

	.settings label {
		display: flex;
		flex-direction: column;
		gap: 0.3rem;
		font-size: 0.78rem;
		color: #9aa4b8;
	}

	.settings input,
	.settings select,
	.composer textarea,
	.inline-create input {
		background: #0f131b;
		color: #e6e9ef;
		border: 1px solid #2a3345;
		border-radius: 0.5rem;
		padding: 0.45rem 0.6rem;
	}

	.settings input {
		min-width: 15rem;
	}

	.hint {
		margin: 0;
		color: #8b94a7;
		font-size: 0.75rem;
	}

	.workspace {
		flex: 1;
		display: grid;
		grid-template-columns: 220px 250px minmax(0, 1fr);
		gap: 0.85rem;
		padding: 0.85rem;
		min-height: 0;
	}

	.panel {
		display: flex;
		flex-direction: column;
		min-height: 0;
		border: 1px solid #232a38;
		border-radius: 0.75rem;
		background: #141925;
		overflow: hidden;
	}

	.panel-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.7rem 0.85rem;
		border-bottom: 1px solid #232a38;
	}

	.panel-head h2 {
		margin: 0;
		font-size: 0.9rem;
		letter-spacing: 0.02em;
		text-transform: uppercase;
		color: #a9b4c7;
	}

	.count {
		font-size: 0.75rem;
		color: #7f8aa0;
	}

	.list {
		flex: 1;
		overflow-y: auto;
		padding: 0.4rem;
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.row {
		text-align: left;
		background: transparent;
		border: 1px solid transparent;
		padding: 0.5rem 0.6rem;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.row:hover:not(:disabled) {
		background: #1a2130;
		border-color: transparent;
	}

	.row.selected {
		background: #1d2a4a;
		border-color: #3d5aa8;
	}

	.row-title {
		display: block;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.empty {
		color: #6f798c;
		font-size: 0.82rem;
		padding: 0.6rem;
		margin: 0;
	}

	.inline-create {
		display: flex;
		gap: 0.4rem;
		padding: 0.55rem;
		border-top: 1px solid #232a38;
	}

	.inline-create input {
		flex: 1;
		min-width: 0;
	}

	.inline-create button {
		width: 2.1rem;
		padding: 0;
		font-size: 1.05rem;
	}

	.chat {
		background: #111620;
	}

	.chat-head {
		align-items: flex-start;
	}

	.chat-head h2 {
		text-transform: none;
		font-size: 1rem;
		color: #e6e9ef;
	}

	.running {
		font-size: 0.78rem;
		color: #f0b46a;
	}

	.messages {
		flex: 1;
		overflow-y: auto;
		padding: 1rem;
		display: flex;
		flex-direction: column;
		gap: 0.85rem;
	}

	.message {
		border: 1px solid #232a38;
		border-radius: 0.7rem;
		background: #161d29;
		padding: 0.65rem 0.8rem;
		max-width: 90%;
	}

	.message.user {
		align-self: flex-end;
		background: #1b2a4a;
		border-color: #33508f;
	}

	.message.streaming {
		border-color: #3d5aa8;
	}

	.message header {
		display: flex;
		justify-content: space-between;
		gap: 1rem;
		font-size: 0.75rem;
		color: #9aa4b8;
		margin-bottom: 0.3rem;
	}

	.message p {
		margin: 0;
		white-space: pre-wrap;
		line-height: 1.45;
	}

	.caret {
		color: #7aa2f7;
	}

	.chat-empty {
		padding: 1.4rem;
		text-align: center;
	}

	.composer {
		display: flex;
		gap: 0.6rem;
		padding: 0.75rem;
		border-top: 1px solid #232a38;
	}

	.composer textarea {
		flex: 1;
		resize: vertical;
		min-height: 2.6rem;
	}

	.composer button {
		align-self: stretch;
		padding-inline: 1.2rem;
		background: #2d4a8f;
		border-color: #3d5aa8;
	}

	.status {
		padding: 0.35rem 0.85rem 0.6rem;
		font-size: 0.76rem;
		color: #8b94a7;
	}

	@media (max-width: 900px) {
		.workspace {
			grid-template-columns: 1fr;
			grid-template-rows: auto auto minmax(0, 1fr);
		}

		.panel {
			min-height: 12rem;
		}

		.panel.chat {
			min-height: 24rem;
		}
	}
</style>
