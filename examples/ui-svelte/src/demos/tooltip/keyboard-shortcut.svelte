<script lang="ts">
  import { Button, Tooltip } from "@zerx-ui/svelte";
</script>

<div style="display: flex; gap: 8px">
  <Tooltip content="Search" shortcut="mod+k">
    {#snippet child(props)}
      <Button {...props} variant="secondary">Search</Button>
    {/snippet}
  </Tooltip>
  <Tooltip content="Open file" shortcut="⇧⌘O">
    {#snippet child(props)}
      <Button {...props} variant="secondary">Open</Button>
    {/snippet}
  </Tooltip>
</div>
