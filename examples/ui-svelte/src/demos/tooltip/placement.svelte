<script lang="ts">
  import { Button, Tooltip } from "@zerx-ui/svelte";

  const sides = [
    ["top", "Top"],
    ["right", "Right"],
    ["bottom", "Bottom"],
    ["left", "Left"],
  ] as const;
</script>

<div style="display: flex; flex-wrap: wrap; gap: 8px">
  {#each sides as [side, label] (side)}
    <Tooltip {side} content="On the {side}">
      {#snippet child(props)}
        <Button {...props} variant="tertiary">{label}</Button>
      {/snippet}
    </Tooltip>
  {/each}
</div>
