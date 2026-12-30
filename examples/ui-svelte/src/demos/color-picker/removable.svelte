<script lang="ts">
  import { Button, ColorPickerPopover } from "@zerx-ui/svelte";

  let color = $state<string | null>("#6B97FF");
</script>

{#if color === null}
  <Button variant="ghost" style="border: 1px dashed var(--zx-border)" onClick={() => (color = "#6B97FF")}>+ Add fill</Button>
{:else}
  <ColorPickerPopover
    value={color}
    onValueChange={(next) => (color = next)}
    triggerLabel="Fill"
    triggerShowRemove
    onTriggerRemove={() => (color = null)}
  />
{/if}
