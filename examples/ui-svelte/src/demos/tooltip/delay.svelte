<script lang="ts">
  import { Button, Tooltip } from "@zerx-ui/svelte";
</script>

<div style="display: flex; gap: 8px">
  <Tooltip content="Opens at once" delayDuration={0}>
    {#snippet child(props)}
      <Button {...props} variant="secondary">No delay</Button>
    {/snippet}
  </Tooltip>
  <Tooltip content="Opens after half a second" delayDuration={500}>
    {#snippet child(props)}
      <Button {...props} variant="secondary">500ms</Button>
    {/snippet}
  </Tooltip>
</div>
