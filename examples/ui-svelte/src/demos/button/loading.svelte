<script lang="ts">
  import { Button } from "@zerx-ui/svelte";

  let publishing = $state(false);

  $effect(() => {
    if (!publishing) return;
    const timer = setTimeout(() => (publishing = false), 2000);
    return () => clearTimeout(timer);
  });
</script>

{#snippet sync()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
    <path d="M20 12a8 8 0 0 1-14 5.3M4 12a8 8 0 0 1 14-5.3M18 3v4h-4M6 21v-4h4" />
  </svg>
{/snippet}

<div style="display: flex; flex-wrap: wrap; gap: 8px">
  <Button loading={publishing} onClick={() => (publishing = true)}>Publish</Button>
  <Button variant="secondary" leadingIcon={sync} loading>Syncing</Button>
  <Button disabled>Unavailable</Button>
</div>
