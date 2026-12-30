<script lang="ts">
  import { Badge } from "@zerx-ui/svelte";

  const runs = [
    ["green", "Passed"],
    ["blue", "Running"],
    ["gray", "Queued"],
    ["red", "Broken"],
  ] as const;
</script>

<div style="display: flex; flex-wrap: wrap; justify-content: center; gap: 16px; color: var(--zx-muted-foreground)">
  {#each runs as [color, label] (label)}
    <Badge variant="ghost" {color}>{label}</Badge>
  {/each}
</div>
