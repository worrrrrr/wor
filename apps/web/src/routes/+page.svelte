<script lang="ts">
  import { Palette, Check } from '@lucide/svelte';

  interface Props {
    name?: string;
    colors?: string[];
    value?: string;
    onchange?: (color: string) => void;
  }

  let {
    name,
    colors = [
      'text-sky-600',
      'text-emerald-600',
      'text-amber-600',
      'text-rose-600',
      'text-violet-600',
      'text-slate-600'
    ],
    value = $bindable(colors[0]),
    onchange
  }: Props = $props();

  let isOpen = $state(false);
  let containerEl: HTMLDivElement | undefined = $state();

  $effect(() => {
    if (!isOpen) return;

    const handleOutside = (e: MouseEvent) => {
      if (containerEl && !containerEl.contains(e.target as Node)) {
        isOpen = false;
      }
    };

    const handleKeydown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') isOpen = false;
    };

    document.addEventListener('mousedown', handleOutside);
    document.addEventListener('keydown', handleKeydown);

    return () => {
      document.removeEventListener('mousedown', handleOutside);
      document.removeEventListener('keydown', handleKeydown);
    };
  });

  function selectColor(color: string) {
    value = color;
    isOpen = false;
    onchange?.(color);
  }
</script>

<div class="relative inline-block" bind:this={containerEl}>
  {#if name}
    <input type="hidden" {name} {value} />
  {/if}

  <!-- Trigger: ไม่มี p-* เพื่อให้ขนาดเท่ากับไอคอนและแนบเนียนไปกับ UI -->
  <button
    type="button"
    aria-label="เลือกสี"
    aria-expanded={isOpen}
    aria-haspopup="listbox"
    onclick={() => (isOpen = !isOpen)}
    class="inline-flex aspect-square items-center justify-center rounded-lg border border-border bg-background leading-none hover:bg-muted focus-visible:outline-2 focus-visible:outline-ring"
  >
    <Palette class={value} />
  </button>

  <!-- Popover Container (ตัวใหญ่สุด): ใส่ p-2 จุดเดียวเพื่อกันวงกลมสีชิดขอบ -->
  {#if isOpen}
    <div
      role="listbox"
      aria-label="รายการสี"
      class="absolute left-0 z-50 mt-2 grid grid-cols-3 gap-2 rounded-xl border border-border bg-popover p-2 shadow-lg"
    >
      {#each colors as color (color)}
        {@const isSelected = value === color}
        <button
          type="button"
          role="option"
          aria-selected={isSelected}
          aria-label={color}
          onclick={() => selectColor(color)}
          class="flex aspect-square items-center justify-center rounded-full border border-border bg-current leading-none transition-transform hover:scale-110 focus-visible:outline-2 focus-visible:outline-ring {color} {isSelected
            ? 'ring-2 ring-ring ring-offset-2 ring-offset-background'
            : ''}"
        >
          <Check class="text-white {isSelected ? 'opacity-100' : 'opacity-0'}" />
        </button>
      {/each}
    </div>
  {/if}
</div>