<script lang="ts">
  import { Button } from "@zerx-ui/svelte";
</script>

{#snippet plus()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <path d="M12 5v14M5 12h14" />
  </svg>
{/snippet}

{#snippet arrow()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <path d="M5 12h14M13 6l6 6-6 6" />
  </svg>
{/snippet}

{#snippet search()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <path d="M17 10.5a6.5 6.5 0 1 1-13 0 6.5 6.5 0 0 1 13 0zM15.2 15.2L20 20" />
  </svg>
{/snippet}

<div style="display: flex; flex-wrap: wrap; gap: 8px">
  <Button leadingIcon={plus}>Add item</Button>
  <Button variant="secondary" trailingIcon={arrow}>Continue</Button>
  <Button variant="tertiary" leadingIcon={search} trailingIcon={arrow}>Filter</Button>
</div>
