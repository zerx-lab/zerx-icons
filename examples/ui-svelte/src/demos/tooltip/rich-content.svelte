<script lang="ts">
  import { Button, Tooltip, tooltipRichAttrs } from "@zerx-ui/svelte";
</script>

{#snippet content()}
  <span {...tooltipRichAttrs()}>
    <span>Sync paused</span>
    <span>Resumes when you are back online.</span>
  </span>
{/snippet}

<Tooltip {content}>
  {#snippet child(props)}
    <Button {...props} variant="secondary">Status</Button>
  {/snippet}
</Tooltip>
