<script lang="ts">
	import { onMount } from 'svelte';
	import { Dices } from '@lucide/svelte';
	import { THEMES, applyCustomTheme, clearCustomVariables, findTheme, type CustomColors } from '#lib/themes';

	type Agent = { id: string; name: string; mode: string; model: string };

	let agents = $state<Agent[]>([]);
	let currentAgentID = $state('');
	let themeID = $state('light');
	let providerCount = $state(0);
	let customColors = $state<CustomColors>({
		surface: '#101418',
		panel: '#161c23',
		text: '#eef3f8',
		muted: '#93a1b0',
		accent: '#6ee7c8'
	});

	const lightThemes = THEMES.filter((theme) => theme.mode === 'light');
	const darkThemes = THEMES.filter((theme) => theme.mode === 'dark');
	const currentName = $derived(themeID === 'custom' ? 'Custom' : findTheme(themeID).name);

	async function load() {
		const savedTheme = localStorage.getItem('wor-theme');
		themeID = savedTheme === 'custom' ? 'custom' : findTheme(savedTheme).id;
		const savedCustom = localStorage.getItem('wor-custom');
		if (savedCustom) {
			try {
				customColors = JSON.parse(savedCustom);
			} catch {
				/* ignore */
			}
		}
		currentAgentID = localStorage.getItem('wor-agent-id') ?? '';
		try {
			const [agentsResponse, providersResponse] = await Promise.all([fetch('/api/agents'), fetch('/api/providers')]);
			const agentsPayload = await agentsResponse.json();
			const providersPayload = await providersResponse.json();
			agents = agentsPayload.data ?? [];
			providerCount = providersPayload.data?.length ?? 0;
			if (!currentAgentID) currentAgentID = agentsPayload.default;
		} catch {
			/* offline */
		}
	}

	function setTheme(nextThemeID: string) {
		clearCustomVariables();
		themeID = nextThemeID;
		document.documentElement.dataset.theme = nextThemeID;
		localStorage.setItem('wor-theme', nextThemeID);
		window.dispatchEvent(new CustomEvent('wor:theme-changed'));
	}

	function randomTheme() {
		const pool = THEMES.filter((theme) => theme.id !== themeID);
		const pick = pool[Math.floor(Math.random() * pool.length)] ?? THEMES[0];
		setTheme(pick.id);
	}

	function updateCustom() {
		applyCustomTheme({ ...customColors });
		themeID = 'custom';
		window.dispatchEvent(new CustomEvent('wor:theme-changed'));
	}

	function setAgent(event: Event) {
		currentAgentID = (event.target as HTMLSelectElement).value;
		localStorage.setItem('wor-agent-id', currentAgentID);
		window.dispatchEvent(new CustomEvent('wor:agent-changed'));
	}

	onMount(load);
</script>

<div class="wrap compact">
	<h1 style="margin: 0;">Settings</h1>
	<p class="muted" style="margin: 2px 0 10px;">การตั้งค่าที่เก็บในเครื่องนี้</p>

	<div class="row" style="justify-content: space-between;">
		<h3 style="margin: 0;">ธีม</h3>
		<button class="ghost" title="สุ่มธีม" aria-label="สุ่มธีม" onclick={randomTheme}><Dices size={16} /></button>
	</div>

	<div class="row" style="gap: 12px; align-items: center; margin-bottom: 10px;">
		<span class="muted" style="width: 46px;">สว่าง</span>
		<span class="muted">{lightThemes.length} ธีม</span>
	</div>
	<div class="theme-gallery">
		{#each lightThemes as theme (theme.id)}
			<button class="theme-card" class:active={themeID === theme.id} onclick={() => setTheme(theme.id)} title={theme.name} aria-label={theme.name}>
				<span class="preview" style={`background:${theme.preview.surface}`}>
					<span class="pv-side" style={`background:${theme.preview.content}`}></span>
					<span class="pv-line" style={`background:${theme.preview.content}; width: 62%;`}></span>
					<span class="pv-line" style={`background:${theme.preview.content}; width: 44%; opacity: .55;`}></span>
					<span class="pv-line" style={`background:${theme.preview.content}; width: 70%; opacity: .35;`}></span>
					<span class="pv-accent" style={`background:${theme.preview.accent}`}></span>
				</span>
				<span class="theme-name">{theme.name}</span>
			</button>
		{/each}
	</div>

	<div class="row" style="gap: 12px; align-items: center; margin: 12px 0 10px;">
		<span class="muted" style="width: 46px;">มืด</span>
		<span class="muted">{darkThemes.length} ธีม</span>
	</div>
	<div class="theme-gallery">
		{#each darkThemes as theme (theme.id)}
			<button class="theme-card" class:active={themeID === theme.id} onclick={() => setTheme(theme.id)} title={theme.name} aria-label={theme.name}>
				<span class="preview" style={`background:${theme.preview.surface}`}>
					<span class="pv-side" style={`background:${theme.preview.content}`}></span>
					<span class="pv-line" style={`background:${theme.preview.content}; width: 62%;`}></span>
					<span class="pv-line" style={`background:${theme.preview.content}; width: 44%; opacity: .55;`}></span>
					<span class="pv-line" style={`background:${theme.preview.content}; width: 70%; opacity: .35;`}></span>
					<span class="pv-accent" style={`background:${theme.preview.accent}`}></span>
				</span>
				<span class="theme-name">{theme.name}</span>
			</button>
		{/each}
	</div>
	<p class="muted" style="margin: 8px 0 0;">{currentName}</p>
	<h3>ธีมกำหนดเอง (Custom)</h3>
	<div class="card" style="display: block;">
		<div class="color-fields">
			<label>พื้นหลัง<input type="color" bind:value={customColors.surface} oninput={updateCustom} /></label>
			<label>แผง<input type="color" bind:value={customColors.panel} oninput={updateCustom} /></label>
			<label>ข้อความ<input type="color" bind:value={customColors.text} oninput={updateCustom} /></label>
			<label>ข้อความรอง<input type="color" bind:value={customColors.muted} oninput={updateCustom} /></label>
			<label>สีเน้น<input type="color" bind:value={customColors.accent} oninput={updateCustom} /></label>
		</div>
		<p class="muted">ปรับแล้วมีผลทันที · พื้นผิว/เส้นขอบคำนวณจากสีที่เลือก</p>
		<div class="row">
			<button class="primary" onclick={updateCustom}>ใช้ธีมนี้</button>
			<button onclick={() => setTheme('light')}>กลับไป Light Modern</button>
		</div>
	</div>

	<div class="compact-grid">
		<div>
			<h3>Agent เริ่มต้น</h3>
			<div class="card" style="display: block;">
				<select value={currentAgentID} onchange={setAgent}>
					{#each agents as agent (agent.id)}
						<option value={agent.id}>{agent.name} · {agent.mode} · {agent.model}</option>
					{/each}
				</select>
				<p class="muted">ใช้เป็นค่าเริ่มต้นเมื่อเปิดแชทใหม่</p>
			</div>
		</div>
		<div>
			<h3>การเชื่อมต่อ</h3>
			<div class="card" style="display: block;">
				<div class="row" style="justify-content: space-between;">
					<span class="muted">providers: {providerCount}</span>
					<a href="/providers">จัดการ →</a>
				</div>
				<div class="row" style="justify-content: space-between; margin-top: 6px;">
					<span class="muted">agents: {agents.length}</span>
					<a href="/agent">จัดการ →</a>
				</div>
			</div>
		</div>
	</div>
</div>