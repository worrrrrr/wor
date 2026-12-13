<script lang="ts">
	import { Chat, type UIMessage } from '@ai-sdk/svelte';
	import { ArrowUp, Square, Sparkles } from '@lucide/svelte';
	import { makeChat, messageText } from '#lib/chat';
	import { loadChatBody, newId, saveChatBody, titleFrom, type AgentDef } from '#lib/entities';
	import { app, upsertChat } from '#lib/app-state.svelte';

	type Props = {
		/** null = a chat that has not been saved yet */
		chatId: string | null;
		agent?: AgentDef | null;
	};

	let { chatId, agent = null }: Props = $props();

	let localId = $state<string>('');
	let id = $state<string>('');
	let saved = $state<boolean>(false);
	let chat = $state.raw<Chat | null>(null);
	let draft = $state('');
	let error = $state('');

	const model = $derived(agent?.model ?? app.settings.model);
	const instructions = $derived(agent?.instructions ?? app.settings.instructions);
	const status = $derived(chat?.status ?? 'ready');
	const messages = $derived<UIMessage[]>(chat?.messages ?? []);
	const busy = $derived(status === 'streaming' || status === 'submitted');

	const examples = [
		'สรุปว่าโปรเจกต์นี้ทำอะไรได้',
		'ช่วยคิดชื่อแอปสั้น ๆ 5 ชื่อ',
		'อธิบาย async/await ให้ฟังแบบง่าย'
	];

	function reset(fromUser = false) {
		if (fromUser && (chat?.messages.length ?? 0) > 0) {
			const ok = confirm('เริ่มแชทใหม่? บทสนทนานี้จะยังอยู่ในรายการแชท');
			if (!ok) return;
			localId = newId('ch');
			id = localId;
			saved = false;
			history.replaceState({}, '', '/');
		}
		error = '';
		draft = '';
		chat = makeChat(
			{ baseUrl: app.settings.baseUrl, model, instructions },
			{
				messages: fromUser ? [] : loadChatBody(id),
				onFinish: (savedMessages) => persist(savedMessages)
			}
		);
	}

	function persist(savedMessages: UIMessage[]) {
		saveChatBody(id, savedMessages);
		upsertChat({ id, title: titleFrom(savedMessages), agentId: agent?.id ?? null });
		if (!saved) {
			saved = true;
			history.replaceState({}, '', `/chat/${id}`);
		}
	}

	// adopt the route's chat id once (the component is keyed by route)
	$effect(() => {
		if (!id) {
			id = chatId ?? newId('ch');
			localId = id;
			saved = Boolean(chatId);
		}
	});

	// rebuild when the agent, model, endpoint or chat changes
	$effect(() => {
		void id;
		void model;
		void instructions;
		void app.settings.baseUrl;
		reset();
	});

	async function send(text: string) {
		const value = text.trim();
		if (!value || !chat || busy) return;
		draft = '';
		error = '';
		try {
			await chat.sendMessage({ text: value });
		} catch (err) {
			error = err instanceof Error ? err.message : String(err);
		}
	}

	function onKeydown(event: KeyboardEvent) {
		if (event.key === 'Enter' && !event.shiftKey) {
			event.preventDefault();
			void send(draft);
		}
	}
</script>

<div class="view">
	{#if messages.length === 0}
		<div class="empty">
			<h1>{agent ? agent.name : 'พร้อมคุยแล้ว'}</h1>
			<p>โมเดลรันบนเครื่องนี้ผ่าน Ollama — ไม่มีอะไรออกไปข้างนอก</p>
			<div class="examples">
				{#each examples as example (example)}
					<button class="chip" type="button" onclick={() => send(example)}>{example}</button>
				{/each}
			</div>
		</div>
	{:else}
		<div class="thread">
			{#each messages as message (message.id)}
				<article class="msg" data-role={message.role}>
					<div class="who">{message.role === 'user' ? 'คุณ' : model}</div>
					<div class="bubble">{messageText(message) || '…'}</div>
				</article>
			{/each}
			{#if busy && status === 'submitted'}
				<p class="hint"><Sparkles size={14} /> กำลังคิด…</p>
			{/if}
		</div>
	{/if}

	{#if error}
		<p class="error" role="alert">{error}</p>
	{/if}

	<div class="composer">
		<div class="composer-inner">
			<button
				class="btn ghost round"
				type="button"
				title="เริ่มแชทใหม่"
				aria-label="เริ่มแชทใหม่"
				onclick={() => reset(true)}
			>
				<Sparkles size={16} />
			</button>
			<textarea
				bind:value={draft}
				onkeydown={onKeydown}
				rows="1"
				placeholder="ถามอะไรก็ได้ — Enter ส่ง, Shift+Enter ขึ้นบรรทัด"
				aria-label="พิมพ์ข้อความ"
			></textarea>
			{#if busy}
				<button class="btn send round" type="button" title="หยุด" aria-label="หยุด" onclick={() => chat?.stop()}>
					<Square size={14} />
				</button>
			{:else}
				<button
					class="btn send round"
					type="button"
					title="ส่ง"
					aria-label="ส่ง"
					disabled={!draft.trim()}
					onclick={() => send(draft)}
				>
					<ArrowUp size={16} />
				</button>
			{/if}
		</div>
		<p class="meta">{model} · Ollama on this machine</p>
	</div>
</div>

<style>
	.view {
		display: flex;
		flex-direction: column;
		flex: 1;
		min-height: 0;
	}

	.thread {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
		padding: var(--space-9) var(--space-10);
		display: grid;
		gap: var(--section-gap);
		align-content: start;
	}

	.msg {
		display: grid;
		gap: var(--space-2);
		max-width: 68ch;
	}
	.msg[data-role='user'] {
		justify-self: end;
		justify-items: end;
	}

	.who {
		font-size: var(--text-xs);
		color: var(--text-faint);
	}

	.bubble {
		padding: var(--space-5) var(--space-6);
		border-radius: var(--radius-lg);
		background: var(--panel-raised);
		border: 1px solid var(--line);
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}
	.msg[data-role='user'] .bubble {
		background: var(--accent-soft);
		border-color: transparent;
	}

	.hint {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		color: var(--text-faint);
		font-size: var(--text-sm);
		margin: 0;
	}

	.error {
		margin: 0 var(--space-10);
		padding: var(--space-4) var(--space-5);
		border-radius: var(--radius-md);
		background: var(--danger-soft);
		color: var(--text);
		font-size: var(--text-sm);
	}

	.chip {
		padding: var(--space-3) var(--space-6);
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-pill);
		background: transparent;
		color: var(--text-muted);
		font-size: var(--text-sm);
		cursor: pointer;
	}
	.chip:hover {
		background: var(--surface-hover);
		color: var(--text);
	}

	.round {
		width: 32px;
		height: 32px;
		padding: 0;
		display: grid;
		place-items: center;
		border-radius: var(--radius-pill);
	}
	.ghost {
		background: transparent;
		border-color: transparent;
		color: var(--text-muted);
	}
	.ghost:hover {
		background: var(--surface-hover);
		color: var(--text);
	}
	.send {
		background: var(--accent);
		color: var(--on-accent);
		border-color: transparent;
	}
	.send:disabled {
		background: var(--surface-hover);
		color: var(--text-faint);
	}

	.meta {
		margin-top: var(--space-3);
		text-align: center;
		font-size: var(--text-2xs);
		color: var(--text-faint);
	}
</style>

