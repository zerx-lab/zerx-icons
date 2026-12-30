<script lang="ts">
  import { Button } from "@zerx-ui/svelte";

  const variants = [
    ["primary", "Primary"],
    ["secondary", "Secondary"],
    ["tertiary", "Tertiary"],
    ["ghost", "Ghost"],
    ["destructive", "Delete"],
  ] as const;
</script>

{#snippet buttons()}
  {#each variants as [variant, label] (variant)}
    <Button {variant}>{label}</Button>
  {/each}
{/snippet}

<div style="display: inline-flex; flex-direction: column; gap: 32px">
  <div style="display: flex; gap: 8px">{@render buttons()}</div>
  <div style="display: flex; flex-direction: column; gap: 8px">{@render buttons()}</div>
</div>
