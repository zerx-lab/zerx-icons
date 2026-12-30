<script lang="ts">
  import { Button, Tooltip } from "@zerx-ui/svelte";
</script>

<div style="display: flex; flex-wrap: wrap; align-items: flex-start; gap: 32px">
  <Tooltip content="Follows along x" followCursor="x">
    {#snippet child(props)}
      <Button {...props} variant="tertiary" style="width: 280px; height: 64px">Wide area</Button>
    {/snippet}
  </Tooltip>
  <Tooltip content="Follows along y" followCursor="y" side="right">
    {#snippet child(props)}
      <Button {...props} variant="tertiary" style="width: 96px; height: 180px">Tall area</Button>
    {/snippet}
  </Tooltip>
</div>
