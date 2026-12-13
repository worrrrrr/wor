<script lang="ts">
	import { Maximize, Minimize, PanelRight, X } from '@lucide/svelte';
	import { app, patchSettings, refreshModels } from '#lib/app-state.svelte';
	import { DEFAULT_SETTINGS } from '#lib/chat';

	let {
		open = $bindable(false),
		max = $bindable(false)
	}: { open?: boolean; max?: boolean } = $props();

	function close() {
		open = false;
		max = false;
	}
</script>

{#if open}
	<section class="panel" data-max={max} aria-label="ตั้งค่า">
		<header>
			<span class="title">ตั้งค่า</span>
			<div class="acts">
				<button
					class="icon"
					type="button"
					title={max ? 'ย่อกลับ' : 'ขยายเต็มกลางจอ'}
					aria-label={max ? 'ย่อกลับ' : 'ขยายเต็มกลางจอ'}
					onclick={() => (max = !max)}
				>
					{#if max}
						<Minimize size={15} />
					{:else}
						<Maximize size={15} />
					{/if}
				</button>
				<button class="icon" type="button" title="ปิด" aria-label="ปิด" onclick={close}>
					<X size={15} />
				</button>
			</div>
		</header>

		<div class="body">
			<label class="field">
				<span class="k">Ollama base URL</span>
				<div class="inline">
					<input
						value={app.settings.baseUrl}
						oninput={(e) => patchSettings({ baseUrl: e.currentTarget.value })}
						spellcheck="false"
					/>
					<button class="btn" type="button" onclick={() => refreshModels()}>ตรวจ</button>
				</div>
				<span class="help">
					{#if app.reachable === null}กำลังตรวจ…
					{:else if app.reachable}เชื่อมต่อได้ · {app.models.length} โมเดล
					{:else}เชื่อมต่อไม่ได้ — ตรวจว่า <code>ollama serve</code> รันอยู่{/if}
				</span>
			</label>

			<label class="field">
				<span class="k">โมเดลเริ่มต้น</span>
				<select
					value={app.settings.model}
					onchange={(e) => patchSettings({ model: e.currentTarget.value })}
				>
					{#each app.models as m (m)}
						<option value={m}>{m}</option>
					{/each}
					{#if !app.models.includes(app.settings.model)}
						<option value={app.settings.model}>{app.settings.model} (ไม่ได้ติดตั้ง)</option>
					{/if}
				</select>
			</label>

			<label class="field">
				<span class="k">System prompt เริ่มต้น</span>
				<textarea
					rows="6"
					value={app.settings.instructions}
					oninput={(e) => patchSettings({ instructions: e.currentTarget.value })}
				></textarea>
			</label>

			<button
				class="btn"
				type="button"
				onclick={() => patchSettings({ instructions: DEFAULT_SETTINGS.instructions })}
			>
				คืนค่า prompt
			</button>
		</div>
	</section>
{:else}
	<button
		class="handle"
		type="button"
		title="เปิดตั้งค่า"
		aria-label="เปิดตั้งค่า"
		onclick={() => (open = true)}
	>
		<PanelRight size={16} />
	</button>
{/if}

<style>
	.panel {
		display: flex;
		flex-direction: column;
		min-height: 0;
		width: var(--right-w);
		flex: 0 0 var(--right-w);
		background: var(--panel);
		border-left: 1px solid var(--line);
	}
	/* maximized = takes the middle of the shell (owner's behaviour) */
	.panel[data-max='true'] {
		flex: 1 1 auto;
		width: auto;
	}

	header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		height: 44px;
		padding: 0 var(--space-4) 0 var(--space-5);
		border-bottom: 1px solid var(--line);
	}
	.title {
		font-size: var(--text-sm);
		font-weight: var(--weight-medium);
	}
	.acts {
		display: flex;
		gap: var(--space-2);
	}

	.body {
		display: flex;
		flex-direction: column;
		gap: var(--space-6);
		padding: var(--space-5);
		overflow-y: auto;
		max-width: 640px;
	}

	.field {
		display: grid;
		gap: var(--space-3);
	}
	.k {
		font-size: var(--text-xs);
		color: var(--text-faint);
		text-transform: uppercase;
		letter-spacing: 0.04em;
	}
	.inline {
		display: flex;
		gap: var(--space-3);
	}
	input,
	select,
	textarea {
		width: 100%;
		padding: var(--space-4) var(--space-5);
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-md);
		background: var(--surface-1);
		color: var(--text);
		font: inherit;
		font-size: var(--text-sm);
	}
	textarea {
		resize: vertical;
	}
	.help {
		font-size: var(--text-xs);
		color: var(--text-faint);
	}

	.icon {
		width: 28px;
		height: 28px;
		display: grid;
		place-items: center;
		padding: 0;
		border: 0;
		border-radius: var(--radius-md);
		background: transparent;
		color: var(--text-muted);
		cursor: pointer;
	}
	.icon:hover {
		background: var(--surface-hover);
		color: var(--text);
	}

	.handle {
		align-self: flex-start;
		width: 32px;
		height: 32px;
		margin-top: var(--space-4);
		display: grid;
		place-items: center;
		border: 0;
		border-radius: var(--radius-md);
		background: transparent;
		color: var(--text-muted);
		cursor: pointer;
	}
	.handle:hover {
		background: var(--surface-hover);
		color: var(--text);
	}
</style>
