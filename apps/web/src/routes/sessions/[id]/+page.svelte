<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';

	const sessionID = page.params.id;

	type Msg = { id: string; role: 'user' | 'assistant' | 'other'; text: string };

	let messages = $state<Msg[]>([]);
	let live = $state('');
	let streaming = $state(false);
	let input = $state('');
	let error = $state('');
	let sending = $state(false);
	let perms = $state<any[]>([]);
	let models = $state<any[]>([]);
	let modelKey = $state('');
	let scroller: HTMLDivElement;
	let es: EventSource | undefined;

	function flatten(m: any): Msg {
		if (m.type === 'user') return { id: m.id, role: 'user', text: m.text ?? '' };
		if (m.type === 'assistant') {
			const parts = (m.content ?? [])
				.map((c: any) => c?.text ?? c?.content ?? '')
				.filter((s: string) => s);
			return { id: m.id, role: 'assistant', text: parts.join('\n') };
		}
		return { id: m.id, role: 'other', text: '' };
	}

	async function json(path: string, init?: RequestInit) {
		const response = await fetch(path, init);
		const body = await response.json().catch(() => ({}));
		if (!response.ok) throw new Error(`${response.status} ${JSON.stringify(body)}`);
		return body;
	}

	async function load() {
		try {
			const payload = await json(`/api/session/${sessionID}/message`);
			messages = (payload.data ?? []).map(flatten);
		} catch (e) {
			error = String(e);
		}
	}

	async function loadPerms() {
		try {
			const payload = await json(`/api/session/${sessionID}/permission`);
			perms = payload.data ?? [];
		} catch {
			/* ignore */
		}
	}

	async function loadModels() {
		try {
			const payload = await json('/api/model');
			models = payload.data ?? [];
		} catch {
			/* ignore */
		}
	}

	async function send() {
		const text = input.trim();
		if (!text || sending) return;
		sending = true;
		error = '';
		live = '';
		try {
			await json(`/api/session/${sessionID}/prompt`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ text })
			});
			input = '';
			streaming = true;
			await load();
		} catch (e) {
			error = String(e);
		}
		sending = false;
	}

	async function removeSession() {
		if (!confirm('ลบ session นี้ถาวร?\nลบแล้วกู้คืนไม่ได้')) return;
		try {
			const response = await fetch(`/api/session/${sessionID}`, { method: 'DELETE' });
			if (!response.ok && response.status !== 404) throw new Error(`${response.status} ${await response.text()}`);
			location.href = '/';
		} catch (e) {
			error = String(e);
		}
	}

	async function interrupt() {
		try {
			await json(`/api/session/${sessionID}/interrupt`, { method: 'POST' });
		} catch (e) {
			error = String(e);
		}
	}

	async function decide(p: any, decision: 'once' | 'always' | 'reject') {
		try {
			await json(`/api/session/${sessionID}/permission/${p.id}/reply`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ decision })
			});
			perms = perms.filter((x) => x.id !== p.id);
		} catch (e) {
			error = String(e);
		}
	}

	function modelKeyOf(m: any) {
		return `${m.providerID}/${m.id}${m.variant ? '#' + m.variant : ''}`;
	}

	async function pickModel(e: Event) {
		const key = (e.target as HTMLSelectElement).value;
		const selectedModel = models.find((entry) => modelKeyOf(entry) === key);
		if (!selectedModel) return;
		try {
			await json(`/api/session/${sessionID}/model`, {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({
					model: { id: selectedModel.id, providerID: selectedModel.providerID, variant: selectedModel.variant }
				})
			});
		} catch (err) {
			error = String(err);
		}
	}

	onMount(() => {
		load();
		loadPerms();
		loadModels();

		es = new EventSource('/api/event');
		es.onmessage = (eventMessage) => {
			let parsedEvent: any;
			try {
				parsedEvent = JSON.parse(eventMessage.data);
			} catch {
				return;
			}
			const eventData = parsedEvent.data ?? {};
			if (eventData.sessionID && eventData.sessionID !== sessionID) return;

			switch (parsedEvent.type) {
				case 'session.text.delta':
					live += eventData.delta ?? '';
					streaming = true;
					break;
				case 'session.text.ended':
					if (eventData.text) live = eventData.text;
					break;
				case 'session.execution.started':
					streaming = true;
					break;
				case 'session.execution.succeeded':
				case 'session.execution.failed':
				case 'session.execution.interrupted':
					streaming = false;
					live = '';
					load();
					break;
				case 'session.inbox.delivered':
					load();
					break;
			}
		};

		const t = setInterval(loadPerms, 3000);
		return () => {
			es?.close();
			clearInterval(t);
		};
	});

	$effect(() => {
		messages;
		live;
		if (scroller) scroller.scrollTop = scroller.scrollHeight;
	});
</script>

<div class="row" style="justify-content: space-between; margin-bottom: 12px;">
	<div class="row">
		<a href="/" class="muted">← sessions</a>
		<button class="del" title="ลบ session นี้" onclick={removeSession}>ลบ session</button>
	</div>
	<div class="row">
		<select bind:value={modelKey} onchange={pickModel} style="max-width: 340px;">
			<option value="">(เลือก model)</option>
			{#each models as m}
				<option value={modelKeyOf(m)}>{modelKeyOf(m)}</option>
			{/each}
		</select>
		{#if streaming}<button onclick={interrupt}>Stop</button>{/if}
	</div>
</div>

{#if error}<p class="error">{error}</p>{/if}

<div bind:this={scroller} style="max-height: calc(100vh - 280px); overflow-y: auto; padding-right: 6px;">
	{#each messages as m (m.id)}
		{#if m.role !== 'other' && m.text}
			<div class="msg {m.role}"><small>{m.role}</small>{m.text}</div>
		{/if}
	{/each}
	{#if live}
		<div class="msg assistant"><small>assistant</small>{live}</div>
	{:else if streaming}
		<div class="msg assistant muted"><small>assistant</small>…</div>
	{/if}
</div>

{#each perms as p (p.id)}
	<div class="perm">
		<strong>Permission: {p.action}</strong>
		<div class="muted">{(p.resources ?? []).join(', ')}</div>
		{#if p.message}<div class="muted">{p.message}</div>{/if}
		<div class="row">
			<button class="primary" onclick={() => decide(p, 'once')}>Allow once</button>
			<button onclick={() => decide(p, 'always')}>Always</button>
			<button onclick={() => decide(p, 'reject')}>Reject</button>
		</div>
	</div>
{/each}

<div class="composer">
	<textarea
		bind:value={input}
		placeholder="พิมพ์ข้อความ… (Enter = ส่ง, Shift+Enter = ขึ้นบรรทัด)"
		onkeydown={(e) => {
			if (e.key === 'Enter' && !e.shiftKey) {
				e.preventDefault();
				send();
			}
		}}
	></textarea>
	<div class="row" style="margin-top: 8px; justify-content: flex-end;">
		<button class="primary" onclick={send} disabled={sending || !input.trim()}>Send</button>
	</div>
</div>