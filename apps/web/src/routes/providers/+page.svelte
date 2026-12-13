<script lang="ts">
	import { onMount } from 'svelte';

	type Preset = {
		id: string;
		name: string;
		type: 'ollama' | 'openai';
		baseURL: string;
		keyUrl?: string;
		hint?: string;
	};
	type Saved = { id: string; name: string; type: string; baseURL?: string; models: string[]; hasKey: boolean };

	let presets = $state<Preset[]>([]);
	let saved = $state<Saved[]>([]);

	let presetID = $state('ollama');
	let apiKey = $state('');
	let baseURL = $state('');
	let models = $state<string[]>([]);
	let model = $state('');
	let loadingModels = $state(false);
	let saving = $state(false);
	let error = $state('');
	let ok = $state('');

	const preset = $derived(presets.find((p) => p.id === presetID));

	async function load() {
		const [p, s] = await Promise.all([
			fetch('/api/providers/presets').then((r) => r.json()),
			fetch('/api/providers').then((r) => r.json())
		]);
		presets = p.data;
		saved = s.data;
		baseURL = preset?.baseURL ?? '';
	}

	function onPresetChange() {
		apiKey = '';
		models = [];
		model = '';
		error = '';
		ok = '';
		baseURL = preset?.baseURL ?? '';
	}

	async function discover() {
		error = '';
		ok = '';
		models = [];
		model = '';
		loadingModels = true;
		try {
			const r = await fetch('/api/providers/discover', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ presetID, baseURL, apiKey })
			});
			const j = await r.json();
			if (!r.ok) throw new Error(j.error ?? String(r.status));
			models = j.data;
			if (!models.length) throw new Error('ไม่พบ model');
			model = models[0];
		} catch (e) {
			error = String(e);
		} finally {
			loadingModels = false;
		}
	}

	async function save() {
		if (!preset || !model) return;
		saving = true;
		error = '';
		ok = '';
		try {
			const r = await fetch('/api/providers', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({
					name: preset.name,
					type: preset.type,
					baseURL: preset.type === 'openai' ? baseURL : preset.baseURL,
					apiKey,
					models
				})
			});
			const j = await r.json();
			if (!r.ok) throw new Error(j.error ?? String(r.status));
			await fetch('/api/providers/default', {
				method: 'POST',
				headers: { 'content-type': 'application/json' },
				body: JSON.stringify({ providerID: j.data.id, model })
			});
			ok = `บันทึก ${j.data.name} (${model}) แล้ว`;
			models = [];
			model = '';
			apiKey = '';
			saved = (await (await fetch('/api/providers')).json()).data;
		} catch (e) {
			error = String(e);
		} finally {
			saving = false;
		}
	}

	async function del(p: Saved) {
		if (!confirm(`ลบ provider "${p.name}"?`)) return;
		const r = await fetch(`/api/providers?id=${encodeURIComponent(p.id)}`, { method: 'DELETE' });
		if (!r.ok && r.status !== 204) error = (await r.json()).error ?? String(r.status);
		else saved = (await (await fetch('/api/providers')).json()).data;
	}

	onMount(load);
</script>

<div class="wrap">
	<h1>Providers</h1>
	<p class="muted" style="margin-top: -8px;">เลือกเจ้า → ใส่คีย์ → ดึง model → บันทึก</p>

	{#if error}<p class="error">{error}</p>{/if}
	{#if ok}<p class="muted" style="color: var(--accent);">{ok}</p>{/if}

	<div class="card" style="display: block; padding: 16px; max-width: 520px;">
		<div class="presets">
			<div class="field">
				<span class="muted">1. เลือกเจ้า</span>
				<select bind:value={presetID} onchange={onPresetChange}>
					{#each presets as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
				</select>
				{#if preset?.hint}<span class="muted">{preset.hint}</span>{/if}
			</div>

			{#if preset?.type === 'openai'}
				<div class="field">
					<span class="muted">2. ใส่คีย์</span>
					<input bind:value={apiKey} type="password" placeholder="API key" />
					{#if preset.keyUrl}
						<span class="muted">ยังไม่มีคีย์ → <a href={preset.keyUrl} target="_blank" rel="noreferrer">ไปขอคีย์</a></span>
					{/if}
					{#if preset.id === 'custom'}
						<input bind:value={baseURL} placeholder="baseURL เช่น https://api.example.com/v1" />
					{/if}
				</div>
			{/if}

			<div class="row">
				<button onclick={discover} disabled={loadingModels}>
					{loadingModels ? 'กำลังดึง…' : 'ดึงรายการ model'}
				</button>
			</div>

			{#if models.length}
				<div class="field">
					<span class="muted">3. เลือก model ({models.length})</span>
					<select bind:value={model}>
						{#each models as m (m)}<option value={m}>{m}</option>{/each}
					</select>
				</div>
				<button class="primary" onclick={save} disabled={saving}>
					{saving ? 'กำลังบันทึก…' : 'บันทึก'}
				</button>
			{/if}
		</div>
	</div>

	<h2>ที่บันทึกไว้</h2>
	{#each saved as p (p.id)}
		<div class="card">
			<span class="dot {p.hasKey || p.type === 'ollama' ? 'on' : 'off'}"></span>
			<div class="grow">
				<strong>{p.name}</strong>
				{#if !p.name.toLowerCase().includes(p.type)}<span class="muted">({p.type})</span>{/if}
				<div class="meta">{p.baseURL ?? 'default'} · {p.models.join(', ')}</div>
			</div>
			{#if p.id !== 'ollama'}<button class="del" onclick={() => del(p)}>ลบ</button>{/if}
		</div>
	{:else}
		<p class="muted">ยังไม่มี</p>
	{/each}
</div>