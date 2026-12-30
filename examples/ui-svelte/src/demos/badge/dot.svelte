<script lang="ts">
  import { Badge } from "@zerx-ui/svelte";
  import { badges } from "./solid.svelte";
</script>

<div style="display: flex; flex-wrap: wrap; justify-content: center; gap: 8px">
  {#each badges as [color, label] (label)}
    <Badge variant="dot" {color}>{label}</Badge>
  {/each}
</div>
