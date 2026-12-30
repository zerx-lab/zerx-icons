<script lang="ts">
  import { Badge, badgeColors } from "@zerx-ui/svelte";
</script>

<div style="display: flex; flex-direction: column; gap: 12px; width: 100%; max-width: 560px">
  {#each ["solid", "dot"] as const as variant (variant)}
    <div style="display: flex; flex-wrap: wrap; justify-content: center; gap: 8px">
      {#each badgeColors as color (color)}
        <Badge {variant} {color}>{color.charAt(0).toUpperCase() + color.slice(1)}</Badge>
      {/each}
    </div>
  {/each}
</div>
