<script module lang="ts">
  export const badges = [
    ["violet", "Design"],
    ["amber", "Research"],
    ["green", "Stable"],
    ["blue", "Docs"],
    ["rose", "Urgent"],
  ] as const;
</script>

<script lang="ts">
  import { Badge } from "@zerx-ui/svelte";
</script>

<div style="display: flex; flex-wrap: wrap; justify-content: center; gap: 8px">
  {#each badges as [color, label] (label)}
    <Badge {color}>{label}</Badge>
  {/each}
</div>
