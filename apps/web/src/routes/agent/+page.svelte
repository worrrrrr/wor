<script lang="ts">
	import { onMount } from 'svelte';

	type Agent = { id: string; name: string; prompt: string; providerID: string; model: string; mode: string };
	type Provider = { id: string; name: string; models: string[] };

	let agents = $state<Agent[]>([]);
	let providers = $state<Provider[]>([]);
	let error = $state('');
	let ok = $state('');

	let name = $state('');
	let prompt = $state('');
	let providerID = $state('');
	let model = $state('');
	let mode = $state<'read-only' | 'read-write' | 'full'>('read-only');
	let saving = $state(false);

	const curProvider = $derived(providers.find((p) => p.id === providerID));

	async function load() {
		const [a, p] = await Promise.all([
			fetch('/api/agents').then((r) => r.json()),
			fetch('/api/providers').then((r) => r.json())
		]);
		agents = a.data;
		providers = p.data;
		if (!providerID) {
			providerID = p.default.providerID;
			model = p.default.model;
		}
	}

	function onProviderChange() {
		const p = providers.find((x) => x.id === providerID);
		if (p?.models.length) model = p.models[0];
	}

	async function add() {
		error = '';
		ok = '';
		if (!name.trim()) {
			error = 'ใส่ชื่อ agent ก่อน';
			return;
		}
		saving = true;
		try {
			const r = await fetch('/api/agents', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ name, prompt, providerID, model, mode })
			});
			const j = await r.json();
			if (!r.ok) throw new Error(j.error ?? String(r.status));
			ok = `เพิ่ม ${j.data.name} แล้ว`;
			name = '';
			prompt = '';
			await load();
		} catch (e) {
			error = String(e);
		} finally {
			saving = false;
		}
	}

	async function del(a: Agent) {
		if (!confirm(`ลบ agent "${a.name}"?`)) return;
		try {
			const r = await fetch(`/api/agents?id=${encodeURIComponent(a.id)}`, { method: 'DELETE' });
			if (!r.ok && r.status !== 204) throw new Error((await r.json()).error ?? String(r.status));
			await load();
		} catch (e) {
			error = String(e);
		}
	}

	onMount(load);
</script>

<div class="wrap">
	<div class="row" style="justify-content: space-between; margin-bottom: 18px;">
		<div>
			<h1 style="margin: 0;">Agents</h1>
			<p class="muted" style="margin: 2px 0 0;">agent แต่ละตัวมี prompt, model และสิทธิ์ tools ต่างกัน</p>
		</div>
	</div>

	{#if error}<p class="error">{error}</p>{/if}
	{#if ok}<p class="muted" style="color: var(--accent);">{ok}</p>{/if}

	{#each agents as a (a.id)}
		<div class="card">
			<div class="grow">
				<div class="row" style="gap: 8px;">
					<strong>{a.name}</strong>
					<span class="badge">{a.mode}</span>
				</div>
				<div class="meta">{a.providerID} · {a.model}</div>
				<div class="meta" style="white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">{a.prompt}</div>
			</div>
			{#if agents.length > 1}<button class="del" onclick={() => del(a)}>ลบ</button>{/if}
		</div>
	{:else}
		<p class="muted">loading…</p>
	{/each}

	<h2 style="margin-top: 26px;">เพิ่ม agent</h2>
	<div class="card" style="display: block; padding: 16px; max-width: 560px;">
		<div class="field" style="gap: 10px;">
			<input bind:value={name} placeholder="ชื่อ เช่น Reviewer, Researcher" />
			<textarea bind:value={prompt} placeholder="system prompt (ว่างได้ = ใช้ค่าเริ่มต้น)"></textarea>
			<div class="row">
				<select bind:value={providerID} onchange={onProviderChange}>
					{#each providers as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
				</select>
				<select bind:value={model}>
					{#each curProvider?.models ?? [] as m (m)}<option value={m}>{m}</option>{/each}
				</select>
			</div>
			<select bind:value={mode}>
				<option value="read-only">read-only (อ่าน/ค้นหา)</option>
				<option value="read-write">read-write (แก้ไฟล์ได้)</option>
				<option value="full">full (แก้ + shell + ลบ)</option>
			</select>
			<button class="primary" onclick={add} disabled={saving}>{saving ? 'กำลังบันทึก…' : 'เพิ่ม agent'}</button>
		</div>
	</div>
</div>