<script lang="ts">
	import { Chat, type UIMessage } from '@ai-sdk/svelte';
	import { ArrowUp, Sparkles, Square } from '@lucide/svelte';
	import { makeChat, messageText } from '#lib/chat';
	import { loadChatBody, newId, saveChatBody, titleFrom, type AgentDef } from '#lib/entities';
	import { app, upsertChat } from '#lib/app-state.svelte';

	type Props = { chatId: string | null; agent?: AgentDef | null };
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
			if (!confirm('เริ่มแชทใหม่? บทสนทนานี้จะยังอยู่ในรายการแชท')) return;
			localId = newId('ch');
			id = localId;
			saved = false;
			history.replaceState({}, '', '/');
		}
		error = '';
		draft = '';
		chat = makeChat(
			{ baseUrl: app.settings.baseUrl, model, instructions },
			{ messages: fromUser ? [] : loadChatBody(id), onFinish: (m) => persist(m) }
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

	$effect(() => {
		if (!id) {
			id = chatId ?? newId('ch');
			localId = id;
			saved = Boolean(chatId);
		}
	});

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

<div class="flex min-h-0 w-full max-w-215 flex-1 flex-col px-3">
	{#if messages.length === 0}
		<div class="m-auto grid max-w-190 place-content-center gap-5 px-8 py-8 text-center">
			<h1 class="text-xl font-semibold">{agent ? agent.name : 'พร้อมคุยแล้ว'}</h1>
			<p class="text-base text-muted">โมเดลรันบนเครื่องนี้ผ่าน Ollama — ไม่มีอะไรออกไปข้างนอก</p>
			<div class="flex flex-wrap justify-center gap-2">
				{#each examples as example (example)}
					<button
						class="cursor-pointer rounded-full border border-line-strong bg-transparent px-3 py-1.5 text-sm text-muted hover:bg-hover hover:text-ink"
						type="button"
						onclick={() => send(example)}
					>
						{example}
					</button>
				{/each}
			</div>
		</div>
	{:else}
		<div class="grid min-h-0 flex-1 content-start gap-5 overflow-y-auto px-2 py-6">
			{#each messages as message (message.id)}
				<article
					class="grid max-w-136 gap-0.5 {message.role === 'user'
						? 'justify-self-end justify-items-end'
						: ''}"
				>
					<div class="text-xs text-faint">{message.role === 'user' ? 'คุณ' : model}</div>
					<div
						class="rounded-lg border px-3 py-2.5 whitespace-pre-wrap [overflow-wrap:anywhere] {message.role ===
						'user'
							? 'border-transparent bg-accent-soft'
							: 'border-line bg-raised'}"
					>
						{messageText(message) || '…'}
					</div>
				</article>
			{/each}
			{#if busy && status === 'submitted'}
				<p class="m-0 flex items-center gap-1.5 text-sm text-faint">
					<Sparkles size={14} /> กำลังคิด…
				</p>
			{/if}
		</div>
	{/if}

	{#if error}
		<p
			class="m-0 mb-2 rounded-md bg-danger-soft px-2.5 py-2 text-sm text-ink"
			role="alert">{error}</p
		>
	{/if}

	<div class="mt-auto px-6 pt-3 pb-8">
		<div
			class="mx-auto grid w-full max-w-180 grid-cols-[auto_minmax(0,1fr)_auto] items-end gap-2 rounded-xl border border-line-strong bg-raised p-2.5 shadow-sm"
		>
			<button
				class="grid h-8 w-8 cursor-pointer place-items-center rounded-full border-0 bg-transparent text-muted hover:bg-hover hover:text-ink"
				type="button"
				title="เริ่มแชทใหม่"
				aria-label="เริ่มแชทใหม่"
				onclick={() => reset(true)}
			>
				<Sparkles size={16} />
			</button>
			<textarea
				class="max-h-45 w-full resize-none border-0 bg-transparent py-1 text-sm leading-relaxed text-ink outline-none"
				bind:value={draft}
				onkeydown={onKeydown}
				rows="1"
				placeholder="ถามอะไรก็ได้ — Enter ส่ง, Shift+Enter ขึ้นบรรทัด"
				aria-label="พิมพ์ข้อความ"
			></textarea>
			{#if busy}
				<button
					class="grid h-8 w-8 cursor-pointer place-items-center rounded-full border-0 bg-accent text-on-accent"
					type="button"
					title="หยุด"
					aria-label="หยุด"
					onclick={() => chat?.stop()}
				>
					<Square size={14} />
				</button>
			{:else}
				<button
					class="grid h-8 w-8 cursor-pointer place-items-center rounded-full border-0 bg-accent text-on-accent disabled:cursor-not-allowed disabled:bg-hover disabled:text-faint"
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
		<p class="mt-1.5 text-center text-[11px] text-faint">{model} · Ollama on this machine</p>
	</div>
</div>

