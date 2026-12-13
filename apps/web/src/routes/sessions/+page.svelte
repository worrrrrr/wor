<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';

	type Chat = { id: string; title: string; model: string; updatedAt: number; messageCount: number };
	type Session = { id: string; title?: string; time?: { updated?: number } };

	let chats = $state<Chat[]>([]);
	let sessions = $state<Session[]>([]);
	let loading = $state(true);
	let error = $state('');

	async function load() {
		loading = true;
		error = '';
		try {
			const [chatsResponse, sessionsResponse] = await Promise.all([fetch('/api/chats'), fetch('/api/session?order=desc&limit=50')]);
			const chatsPayload = await chatsResponse.json();
			chats = chatsPayload.data ?? [];
			if (sessionsResponse.ok) {
				const sessionsPayload = await sessionsResponse.json();
				sessions = sessionsPayload.data ?? [];
			}
		} catch (requestError) {
			error = String(requestError);
		} finally {
			loading = false;
		}
	}

	function newChat() {
		goto('/');
	}

	async function removeChat(chat: Chat) {
		if (!confirm(`ลบแชท "${chat.title}"?`)) return;
		await fetch(`/api/chats/${chat.id}`, { method: 'DELETE' });
		chats = chats.filter((entry) => entry.id !== chat.id);
	}

	async function removeSession(session: Session) {
		if (!confirm(`ลบ session "${session.title ?? session.id}" ถาวร?`)) return;
		try {
			const response = await fetch(`/api/session/${session.id}`, { method: 'DELETE' });
			if (!response.ok && response.status !== 404) throw new Error(String(response.status));
			sessions = sessions.filter((entry) => entry.id !== session.id);
		} catch (requestError) {
			error = String(requestError);
		}
	}

	onMount(load);
</script>

<div class="wrap">
	<div class="row" style="justify-content: space-between; margin-bottom: 18px;">
		<div>
			<h1 style="margin: 0;">Sessions</h1>
			<p class="muted" style="margin: 2px 0 0;">แชทของ wor-ui และ session ของ engine</p>
		</div>
		<button class="primary" onclick={newChat}>+ New chat</button>
	</div>

	{#if error}<p class="error">{error}</p>{/if}

	<h2 style="margin-top: 0;">Chats</h2>
	{#each chats as chat (chat.id)}
		<div class="card">
			<a class="grow" href={`/chat/${chat.id}`}>
				<strong>{chat.title}</strong>
				<div class="meta">{chat.model || 'default'} · {chat.messageCount} ข้อความ · {new Date(chat.updatedAt).toLocaleString()}</div>
			</a>
			<button class="del" onclick={() => removeChat(chat)}>ลบ</button>
		</div>
	{:else}
		{#if !loading}<p class="muted">ยังไม่มีแชท — กด New chat</p>{/if}
	{/each}

	<h2 style="margin-top: 26px;">Engine sessions</h2>
	{#each sessions as session (session.id)}
		<div class="card">
			<a class="grow" href={`/sessions/${session.id}`}>
				<strong>{session.title || '(untitled)'}</strong>
				<div class="meta">
					{session.id}{#if session.time?.updated} · {new Date(session.time.updated).toLocaleString()}{/if}
				</div>
			</a>
			<button class="del" onclick={() => removeSession(session)}>ลบ</button>
		</div>
	{:else}
		{#if !loading}<p class="muted">ยังไม่มี session</p>{/if}
	{/each}
</div>