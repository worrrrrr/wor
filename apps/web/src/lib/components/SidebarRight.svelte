<script lang="ts">
	import { RotateCcw, Server } from '@lucide/svelte';
	import { DEFAULT_SETTINGS, type Settings } from '#lib/chat';

	type Props = {
		settings: Settings;
		reachable: boolean | null;
		onChange: (patch: Partial<Settings>) => void;
	};

	let { settings, reachable, onChange }: Props = $props();
</script>

<aside class="right right-inner">
	<div class="head">
		<span>ตั้งค่า</span>
	</div>

	<label class="field">
		<span class="k">Ollama base URL</span>
		<input
			value={settings.baseUrl}
			oninput={(e) => onChange({ baseUrl: e.currentTarget.value })}
			spellcheck="false"
		/>
		<span class="help">
			<Server size={12} />
			{#if reachable === null}
				กำลังตรวจ…
			{:else if reachable}
				เชื่อมต่อได้
			{:else}
				เชื่อมต่อไม่ได้ — ตรวจว่า <code>ollama serve</code> รันอยู่
			{/if}
		</span>
	</label>

	<label class="field">
		<span class="k">System prompt</span>
		<textarea
			rows="6"
			value={settings.instructions}
			oninput={(e) => onChange({ instructions: e.currentTarget.value })}
		></textarea>
	</label>

	<button
		class="btn"
		type="button"
		onclick={() => onChange({ baseUrl: DEFAULT_SETTINGS.baseUrl, instructions: DEFAULT_SETTINGS.instructions })}
	>
		<RotateCcw size={14} />
		คืนค่าเริ่มต้น
	</button>

	<p class="note">
		ทุกอย่างรันในเบราว์เซอร์ คุยกับ Ollama ที่ <code>127.0.0.1</code> ตรง ๆ — ไม่มี server ของแอป
		และไม่มีคีย์หลุดออกไปไหน
	</p>
</aside>

<style>
	.right-inner {
		display: flex;
		flex-direction: column;
		gap: var(--space-7);
		padding: var(--space-6);
		height: 100%;
		min-width: 0;
		overflow-y: auto;
		overflow-x: hidden;
	}

	.head {
		display: flex;
		align-items: center;
		height: var(--toggle-size);
		padding-right: 44px;
		font-weight: var(--weight-medium);
		justify-content: flex-end;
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

	input,
	textarea {
		width: 100%;
		padding: var(--space-4) var(--space-5);
		border: 1px solid var(--line-strong);
		border-radius: var(--radius-md);
		background: var(--surface-1);
		color: var(--text);
		font: inherit;
		font-size: var(--text-sm);
		resize: vertical;
	}

	.help {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		font-size: var(--text-xs);
		color: var(--text-faint);
	}

	code {
		font-size: var(--text-2xs);
		padding: 1px 4px;
		border-radius: var(--radius-xs);
		background: var(--surface-3);
	}

	.note {
		margin-top: auto;
		font-size: var(--text-xs);
		color: var(--text-faint);
		line-height: var(--leading-normal);
		overflow-wrap: anywhere;
	}
</style>

