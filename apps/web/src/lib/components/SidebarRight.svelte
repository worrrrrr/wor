<script lang="ts">
	import { Maximize, Minimize, PanelRight, X } from '@lucide/svelte';
	import { app, patchSettings, refreshModels } from '#lib/app-state.svelte';
	import { DEFAULT_SETTINGS } from '#lib/chat';

	let {
		open = $bindable(false),
		max = $bindable(false)
	}: { open?: boolean; max?: boolean } = $props();

	const iconBtn =
		'grid h-7 w-7 cursor-pointer place-items-center rounded-md border-0 bg-transparent text-muted hover:bg-hover hover:text-ink';
	const field =
		'w-full rounded-md border border-line-strong bg-bg px-2.5 py-2 text-sm text-ink';

	function close() {
		open = false;
		max = false;
	}
</script>

{#if open}
	<section
		class="flex min-h-0 flex-col border-l border-line bg-panel {max ? 'flex-1' : 'w-80 shrink-0'}"
		aria-label="ตั้งค่า"
	>
		<header class="flex h-11 items-center justify-between border-b border-line pr-2 pl-3">
			<span class="text-sm font-medium">ตั้งค่า</span>
			<div class="flex gap-1">
				<button
					class={iconBtn}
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
				<button class={iconBtn} type="button" title="ปิด" aria-label="ปิด" onclick={close}>
					<X size={15} />
				</button>
			</div>
		</header>

		<div class="flex max-w-160 flex-col gap-5 overflow-y-auto p-3">
			<label class="grid gap-1.5">
				<span class="text-xs tracking-wide text-faint uppercase">Ollama base URL</span>
				<div class="flex gap-1.5">
					<input
						class={field}
						value={app.settings.baseUrl}
						oninput={(e) => patchSettings({ baseUrl: e.currentTarget.value })}
						spellcheck="false"
					/>
					<button
						class="cursor-pointer rounded-md border border-line-strong bg-raised px-2.5 py-2 text-sm text-ink hover:bg-hover"
						type="button"
						onclick={() => refreshModels()}
					>
						ตรวจ
					</button>
				</div>
				<span class="text-xs text-faint">
					{#if app.reachable === null}กำลังตรวจ…
					{:else if app.reachable}เชื่อมต่อได้ · {app.models.length} โมเดล
					{:else}เชื่อมต่อไม่ได้ — ตรวจว่า <code class="rounded-sm bg-raised px-1">ollama serve</code> รันอยู่{/if}
				</span>
			</label>

			<label class="grid gap-1.5">
				<span class="text-xs tracking-wide text-faint uppercase">โมเดลเริ่มต้น</span>
				<select
					class={field}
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

			<label class="grid gap-1.5">
				<span class="text-xs tracking-wide text-faint uppercase">System prompt เริ่มต้น</span>
				<textarea
					class="{field} resize-y"
					rows="6"
					value={app.settings.instructions}
					oninput={(e) => patchSettings({ instructions: e.currentTarget.value })}
				></textarea>
			</label>

			<button
				class="cursor-pointer self-start rounded-md border border-line-strong bg-raised px-2.5 py-2 text-sm text-ink hover:bg-hover"
				type="button"
				onclick={() => patchSettings({ instructions: DEFAULT_SETTINGS.instructions })}
			>
				คืนค่า prompt
			</button>
		</div>
	</section>
{:else}
	<button
		class="mt-2 ml-2 grid h-8 w-8 cursor-pointer place-items-center self-start rounded-md border-0 bg-transparent text-muted hover:bg-hover hover:text-ink"
		type="button"
		title="เปิดตั้งค่า"
		aria-label="เปิดตั้งค่า"
		onclick={() => (open = true)}
	>
		<PanelRight size={16} />
	</button>
{/if}

