<script lang="ts">
  import './layout.css';
  import type { Snippet } from 'svelte';

  interface Props {
    children: Snippet;
  }

  let { children }: Props = $props();
</script>

<!-- 1. Viewport Shell: ล็อกเต็มจอ ตัด Browser Scroll ทิ้ง -->
<div class="flex h-dvh w-screen overflow-hidden bg-white text-slate-900">
  
  <!-- 2. Navigation Zone (Rail / Sidebar): นิ่งสนิท ห้ามใส่ overflow-hidden ถ้ามี Flyout -->
  <aside class="relative z-30 flex w-16 shrink-0 flex-col border-r border-slate-200 bg-slate-50">
    <!-- Slot สำหรับ Rail Icons -->
  </aside>

  <!-- 3. Main Content Column: บังคับ min-h-0 min-w-0 เพื่อให้ลูกจัดการ Scroll เอง -->
  <div class="relative z-0 flex min-h-0 min-w-0 flex-1 flex-col">
    
    <!-- Top Header: ล็อกความสูงคงที่ นิ่งสนิท -->
    <header class="relative z-20 flex h-14 shrink-0 items-center justify-between border-b border-slate-200 bg-white px-6">
      <!-- Breadcrumb / Title / Action Buttons -->
    </header>

    <!-- Scrollable Viewport: พื้นที่เดียวที่ Scroll ได้ + จองราง Scrollbar ล่วงหน้า -->
    <main class="min-h-0 flex-1 overflow-y-auto [scrollbar-gutter:stable]">
      {@render children()}
    </main>

  </div>
</div>