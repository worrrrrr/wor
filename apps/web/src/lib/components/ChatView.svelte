<script lang="ts">
	import { onMount } from 'svelte';
	import { ArrowDown, ArrowUp, Copy, Cpu, Plug, Plus, RotateCcw, Square, Trash, Wrench } from '@lucide/svelte';

	let { chatID = null }: { chatID?: string | null } = $props();

	type M = { role: 'user' | 'assistant'; content: string };
	type P = { id: string; name: string; models: string[] };
	type A = { id: string; name: string; mode: string; providerID: string; model: string };

	let messages = $state<M[]>([]);
	let input = $state('');
	let answer = $state('');
	let busy = $state(false);
	let error = $state('');

	let providers = $state<P[]>([]);
	let agents = $state<A[]>([]);
	let providerID = $state('ollama');
	let model = $state('lfm3:1.7b');
	let agentID = $state('');

	let pickerOpen = $state(false);
	let menuOpen = $state(false);
	let q = $state('');
	let freeOnly = $state(false);
	let activeCommandIndex = $state(0);

	let scroller: HTMLDivElement;
	let atBottom = $state(true);
	let copiedIndex = $state(-1);
	let ctrl: AbortController | undefined;

	const isFree = (name: string) => /free/i.test(name);
	const curProvider = $derived(providers.find((provider) => provider.id === providerID));
	const curAgent = $derived(agents.find((agent) => agent.id === agentID));
	const suggestions = ['สรุปโครงสร้างโปรเจกต์นี้', 'หาไฟล์ที่ใหญ่ที่สุด 5 ไฟล์', 'มีอะไรควรแก้ในโปรเจกต์นี้'];

	const hour = new Date().getHours();
	const greeting = hour < 11 ? 'สวัสดีตอนเช้า' : hour < 17 ? 'สวัสดีตอนบ่าย' : 'สวัสดีตอนเย็น';

	const menuVisible = $derived(menuOpen || input.startsWith('/'));
	const slash = $derived(input.startsWith('/') ? input.slice(1).trim().toLowerCase() : '');

	const commands = $derived(
		[
			{ id: 'model', ico: Cpu, label: 'Model', desc: `ตอนนี้ ${curProvider?.name ?? providerID} · ${model}`, run: () => { pickerOpen = true; input = ''; } },
			{ id: 'providers', ico: Plug, label: 'Providers', desc: 'เพิ่มคีย์ / โมเดลใหม่', run: () => { location.href = '/providers'; } },
			{ id: 'tools', ico: Wrench, label: 'Tools', desc: 'ตั้งค่า agent / สิทธิ์ tools', run: () => { location.href = '/agent'; } },
			{ id: 'clear', ico: Trash, label: 'Clear chat', desc: 'ล้างประวัติแชทนี้', run: () => { clearAll(); input = ''; } },
			{ id: 'stop', ico: Square, label: 'Stop', desc: 'หยุดคำตอบที่กำลังมา', run: () => { stop(); input = ''; } }
		].filter((command) => !slash || (command.label + ' ' + command.desc).toLowerCase().includes(slash))
	);

	const groups = $derived(
		providers
			.map((provider) => ({
				provider,
				models: provider.models.filter(
					(name) =>
						(!freeOnly || isFree(name)) &&
						(!q || (provider.name + ' ' + name).toLowerCase().includes(q.toLowerCase()))
				)
			}))
			.filter((group) => group.models.length)
	);

	function focusOnMount(node: HTMLInputElement) {
		node.focus();
	}

	function applyAgent(id: string) {
		const agent = agents.find((entry) => entry.id === id);
		if (!agent) return;
		agentID = agent.id;
		providerID = agent.providerID;
		model = agent.model;
		localStorage.setItem('wor-agent-id', agent.id);
		window.dispatchEvent(new CustomEvent('wor:agent-changed'));
	}

	function choose(nextProviderID: string, nextModel: string) {
		providerID = nextProviderID;
		model = nextModel;
		pickerOpen = false;
		q = '';
		localStorage.setItem('wor-agent-model', JSON.stringify({ providerID: nextProviderID, model: nextModel }));
		if (chatID) {
			fetch(`/api/chats/${chatID}`, {
				method: 'PATCH',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ providerID: nextProviderID, model: nextModel, agentID })
			}).catch(() => {});
		}
	}

	async function loadProviders() {
		const response = await fetch('/api/providers');
		const payload = await response.json();
		providers = payload.data;
		const saved = localStorage.getItem('wor-agent-model');
		if (saved) {
			const parsed = JSON.parse(saved);
			const existing = providers.find((provider) => provider.id === parsed.providerID);
			if (existing?.models.includes(parsed.model)) {
				providerID = parsed.providerID;
				model = parsed.model;
				return;
			}
		}
		providerID = payload.default.providerID;
		model = payload.default.model;
	}

	async function loadChat() {
		if (!chatID) return;
		const response = await fetch(`/api/chats/${chatID}`);
		if (!response.ok) {
			error = 'ไม่พบแชทนี้';
			return;
		}
		const payload = await response.json();
		messages = (payload.data.messages ?? []).map((message: M) => ({ role: message.role, content: message.content }));
		agentID = payload.data.agentID ?? '';
		providerID = payload.data.providerID || providerID;
		model = payload.data.model || model;
	}

	async function persistMessage(message: M) {
		if (!chatID) return;
		await fetch(`/api/chats/${chatID}`, {
			method: 'PATCH',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({ message })
		}).catch(() => {});
	}

	async function saveFirstMessage(text: string) {
		const response = await fetch('/api/chats', {
			method: 'POST',
			headers: { 'content-type': 'application/json' },
			body: JSON.stringify({
				agentID,
				providerID,
				model,
				title: text.slice(0, 80),
				message: { role: 'user', content: text }
			})
		});
		const payload = await response.json();
		chatID = payload.data.id;
		history.replaceState({}, '', `/chat/${chatID}`);
	}

	async function loadAgents() {
		const response = await fetch('/api/agents');
		const payload = await response.json();
		agents = payload.data;
		const saved = localStorage.getItem('wor-agent-id');
		const pick = agents.find((agent) => agent.id === saved) ?? agents.find((agent) => agent.id === payload.default);
		if (pick && !chatID) applyAgent(pick.id);
	}

	onMount(async () => {
		await loadProviders();
		await loadAgents();
		await loadChat();
		window.addEventListener('keydown', onWindowKeydown);
		window.addEventListener('wor:new-chat', () => {
			messages = [];
			input = '';
			answer = '';
			error = '';
			chatID = null;
			history.replaceState({}, '', '/');
		});
	});

	async function send() {
		const text = input.trim();
		if (!text || busy || text.startsWith('/')) return;
		input = '';
		error = '';
		answer = '';
		busy = true;

		const next: M[] = [...messages, { role: 'user', content: text }];
		messages = next;

		if (chatID) await persistMessage({ role: 'user', content: text });
		else await saveFirstMessage(text);

		ctrl = new AbortController();
		try {
			const response = await fetch('/api/agent', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ messages: next, agentID, providerID, model }),
				signal: ctrl.signal
			});
			if (!response.ok || !response.body) throw new Error(`${response.status} ${await response.text()}`);

			const reader = response.body.getReader();
			const decoder = new TextDecoder();
			for (;;) {
				const { done, value } = await reader.read();
				if (done) break;
				answer += decoder.decode(value, { stream: true });
			}
			if (!answer.trim()) {
				error = 'โมเดลไม่ส่งคำตอบ (อาจติด tool loop หรือ provider error) — ดู log ของ server';
				messages = next;
				return;
			}
			const finished: M[] = [...next, { role: 'assistant', content: answer }];
			messages = finished;
			await persistMessage({ role: 'assistant', content: answer });
		} catch (requestError) {
			error = String(requestError).includes('abort') ? 'หยุดแล้ว' : String(requestError);
		} finally {
			busy = false;
			answer = '';
			ctrl = undefined;
		}
	}

	function stop() {
		ctrl?.abort();
	}

	async function copyMessage(text: string, index: number) {
		try {
			await navigator.clipboard.writeText(text);
		} catch {
			const helper = document.createElement('textarea');
			helper.value = text;
			document.body.appendChild(helper);
			helper.select();
			document.execCommand('copy');
			document.body.removeChild(helper);
		}
		copiedIndex = index;
		setTimeout(() => (copiedIndex = -1), 1200);
	}

	function retryLast() {
		const lastUser = [...messages].reverse().find((message) => message.role === 'user');
		if (!lastUser || busy) return;
		error = '';
		input = lastUser.content;
		messages = messages.filter((message) => message !== lastUser);
		send();
	}

	function scrollToBottom() {
		if (scroller) scroller.scrollTop = scroller.scrollHeight;
		atBottom = true;
	}

	function onScroll(event: Event) {
		const element = event.currentTarget as HTMLDivElement;
		atBottom = element.scrollHeight - element.scrollTop - element.clientHeight < 60;
	}

	function onWindowKeydown(event: KeyboardEvent) {
		if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'n') {
			event.preventDefault();
			messages = [];
			input = '';
			history.replaceState({}, '', '/');
		}
		if (event.key === 'Escape' && busy) stop();
	}

	function clearAll() {
		if (!confirm('ล้างประวัติแชททั้งหมด?')) return;
		messages = [];
	}

	function onKeydown(event: KeyboardEvent) {
		if (menuVisible && commands.length) {
			if (event.key === 'ArrowDown') {
				event.preventDefault();
				activeCommandIndex = (activeCommandIndex + 1) % commands.length;
				return;
			}
			if (event.key === 'ArrowUp') {
				event.preventDefault();
				activeCommandIndex = (activeCommandIndex - 1 + commands.length) % commands.length;
				return;
			}
			if (event.key === 'Enter') {
				event.preventDefault();
				(commands[activeCommandIndex] ?? commands[0]).run();
				return;
			}
			if (event.key === 'Escape') {
				menuOpen = false;
				input = '';
				return;
			}
		}
		if (event.key === 'Enter' && !event.shiftKey) {
			event.preventDefault();
			send();
		}
	}

	$effect(() => {
		slash;
		activeCommandIndex = 0;
	});

	$effect(() => {
		messages;
		answer;
		if (scroller) scroller.scrollTop = scroller.scrollHeight;
	});
</script>

<div class="chat">
	<div class="chat-scroll" bind:this={scroller} onscroll={onScroll}>
		<div class="chat-inner">
			{#if messages.length === 0 && !answer && !busy}
				<div class="greeting">
					<h1>{greeting}</h1>
					<p>จะให้ช่วยอะไรวันนี้? — agent มี tools อ่าน/ค้นหา/แก้ไฟล์ในโปรเจกต์</p>
					<div class="chips">
						{#each suggestions as suggestion (suggestion)}
							<button onclick={() => (input = suggestion)}>{suggestion}</button>
						{/each}
					</div>
				</div>
			{/if}

			{#each messages as message, index (index)}
				{#if message.role === 'assistant' && !message.content.trim()}
					{@const ignored = true}
				{:else}
				<div class="msg {message.role}">
					<div class="role">{message.role === 'user' ? 'YOU' : 'AI'}</div>
					<div class="body">
						{message.content}
						{#if message.role === 'assistant'}
							<div class="msg-actions">
								<button class="ghost mini" title="คัดลอก" aria-label="คัดลอก" onclick={() => copyMessage(message.content, index)}>
									{#if copiedIndex === index}<span class="mini-text">คัดลอกแล้ว</span>{:else}<Copy size={13} />{/if}
								</button>
							</div>
						{/if}
					</div>
				</div>
				{/if}
			{/each}

			{#if answer}
				<div class="msg assistant"><div class="role">AI</div><div class="body">{answer}</div></div>
			{:else if busy}
				<div class="msg assistant"><div class="role">AI</div><div class="body muted">กำลังคิด…</div></div>
			{/if}
		</div>
	</div>

	{#if !atBottom}
		<button class="scroll-bottom" title="ไปล่างสุด" aria-label="ไปล่างสุด" onclick={scrollToBottom}><ArrowDown size={15} /></button>
	{/if}

	<div class="composer-wrap">
		<div class="composer-inner">
			{#if error}
				<div class="error-row">
					<p class="error">{error}</p>
					<button class="ghost" onclick={retryLast}><RotateCcw size={13} /> ลองใหม่</button>
				</div>
			{/if}

			<div class="composer-box">
				{#if menuVisible || pickerOpen}
					<button
						class="backdrop"
						aria-label="ปิด"
						onclick={() => {
							menuOpen = false;
							pickerOpen = false;
						}}
					></button>
				{/if}

				{#if menuVisible}
					<div class="menu">
						{#each commands as command, index (command.id)}
							{@const Icon = command.ico}
							<button
								class="menu-row"
								class:active={index === activeCommandIndex}
								onmouseenter={() => (activeCommandIndex = index)}
								onclick={command.run}
							>
								<span class="ico"><Icon size={16} /></span>
								<span>
									<span class="t">{command.label}</span>
									<span class="d">{command.desc}</span>
								</span>
							</button>
						{:else}
							<div class="muted" style="padding: 8px 10px;">ไม่พบคำสั่ง</div>
						{/each}
					</div>
				{/if}

				{#if pickerOpen}
					<div class="picker">
						<input bind:value={q} placeholder="ค้นหาโมเดล" use:focusOnMount />
						<label class="row muted" style="gap: 6px; margin: 8px 0;">
							<input type="checkbox" bind:checked={freeOnly} style="width: auto;" />
							เฉพาะฟรี
						</label>
						<div class="picker-list">
							{#each groups as group (group.provider.id)}
								<div class="picker-group">{group.provider.name}</div>
								{#each group.models as name (name)}
									<button class="pick-row" onclick={() => choose(group.provider.id, name)}>
										<span class="check">{providerID === group.provider.id && model === name ? '✓' : ''}</span>
										<span class="grow" style="text-align: left;">{name}</span>
										{#if isFree(name)}<span class="badge">ฟรี</span>{/if}
									</button>
								{/each}
							{:else}
								<div class="muted" style="padding: 8px;">ไม่พบ model</div>
							{/each}
						</div>
					</div>
				{/if}

				<div class="row" style="align-items: flex-start;">
					<button class="plus-btn ghost" aria-label="เมนู" onclick={() => (menuOpen = !menuOpen)}><Plus size={18} /></button>
					<textarea
						bind:value={input}
						placeholder="Ask anything, หรือพิมพ์ / สำหรับคำสั่ง"
						onkeydown={onKeydown}
					></textarea>
				</div>

				<div class="composer-bar">
					<div class="row">
						<select class="agent-select" value={agentID} onchange={(event) => applyAgent((event.target as HTMLSelectElement).value)} title="เลือก agent">
							{#each agents as agent (agent.id)}<option value={agent.id}>{agent.name}</option>{/each}
						</select>
						<button class="model-btn" onclick={() => (pickerOpen = !pickerOpen)}>
							{curProvider?.name ?? providerID} · {model} <span class="muted">▾</span>
						</button>
						{#if curAgent}<span class="muted">{curAgent.mode}</span>{/if}
					</div>
					<div class="row">
						{#if messages.length > 0}<button class="ghost" onclick={clearAll}>ล้าง</button>{/if}
						{#if busy}<button onclick={stop}>Stop</button>{/if}
						<button class="send-btn" aria-label="ส่งข้อความ" onclick={send} disabled={busy || !input.trim() || input.startsWith('/')}><ArrowUp size={16} /></button>
					</div>
				</div>
			</div>
		</div>
	</div>
</div>