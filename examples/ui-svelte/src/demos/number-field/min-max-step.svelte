<script lang="ts">
  import { NumberField } from "@zerx-ui/svelte";

  let radius = $state<number | null>(8);
</script>

<div style="display: flex; flex-direction: column; gap: 8px; width: 176px">
  <NumberField bind:value={radius} min={0} max={24} step={2} ariaLabel="Corner radius" />
  <span style="color: var(--zx-muted-foreground); font-size: 13px; font-variant-numeric: tabular-nums">
    Value: {radius ?? "empty"}
  </span>
</div>
