<script lang="ts">
  import { Button, Tooltip } from "@zerx-ui/svelte";
</script>

<Tooltip content="Save your changes">
  {#snippet child(props)}
    <Button {...props} variant="secondary">Save</Button>
  {/snippet}
</Tooltip>
