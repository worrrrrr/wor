<script lang="ts">
	import favicon from '#lib/assets/favicon.svg';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
</svelte:head>

{@render children()}

<style>
	:global(html, body) {
		margin: 0;
		min-height: 100%;
		background: #0d1016;
		color: #e6e9ef;
		font-family:
			ui-sans-serif,
			system-ui,
			-apple-system,
			'Segoe UI',
			Roboto,
			'Helvetica Neue',
			sans-serif;
	}

	:global(*) {
		box-sizing: border-box;
	}

	:global(button, input, select, textarea) {
		font: inherit;
	}
</style>
