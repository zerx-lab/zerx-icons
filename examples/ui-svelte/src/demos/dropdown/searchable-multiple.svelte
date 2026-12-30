<script lang="ts">
  import {
    Button,
    DropdownContent,
    DropdownEmpty,
    DropdownMenu,
    DropdownSearch,
    DropdownTrigger,
    filterByQuery,
    MenuItem,
  } from "@zerx-ui/svelte";

  const labels = ["Accessibility", "Bug", "Design", "Documentation", "Enhancement", "Performance", "Question", "Security"];
  let query = $state("");
  let picked = $state(["Bug"]);
  const matches = $derived(filterByQuery(labels, query, (label) => label));

  function toggle(label: string) {
    picked = picked.includes(label) ? picked.filter((other) => other !== label) : [...picked, label];
  }
</script>

<div style="display: flex; justify-content: center; align-items: flex-start; height: 448px">
  <DropdownMenu>
    <DropdownTrigger>
      {#snippet child(props)}
        <Button {...props} variant="secondary">Labels ({picked.length})</Button>
      {/snippet}
    </DropdownTrigger>
    <DropdownContent multiple>
      <DropdownSearch bind:value={query} placeholder="Search labels…" />
      {#each matches as label (label)}
        <MenuItem value={label} {label} checked={picked.includes(label)} onSelect={() => toggle(label)} />
      {/each}
      {#if matches.length === 0}
        <DropdownEmpty>No labels found</DropdownEmpty>
      {/if}
    </DropdownContent>
  </DropdownMenu>
</div>
