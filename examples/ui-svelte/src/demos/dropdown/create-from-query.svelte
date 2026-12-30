<script lang="ts">
  import {
    Button,
    canCreate,
    createItemLabel,
    DropdownContent,
    DropdownMenu,
    DropdownSearch,
    DropdownTrigger,
    filterByQuery,
    MenuItem,
  } from "@zerx-ui/svelte";

  let tags = $state(["Design", "Engineering", "Marketing", "Research", "Sales"]);
  let picked = $state(["Design"]);
  let query = $state("");

  function toggle(tag: string) {
    picked = picked.includes(tag) ? picked.filter((other) => other !== tag) : [...picked, tag];
  }

  function create() {
    const tag = query.trim();
    tags.push(tag);
    picked.push(tag);
    query = "";
  }
</script>

{#snippet plus()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path d="M12 5v14M5 12h14" />
  </svg>
{/snippet}

<div style="display: flex; justify-content: center; align-items: flex-start; height: 508px">
  <DropdownMenu>
    <DropdownTrigger>
      {#snippet child(props)}
        <Button {...props} variant="secondary">Tags ({picked.length})</Button>
      {/snippet}
    </DropdownTrigger>
    <DropdownContent multiple>
      <DropdownSearch bind:value={query} placeholder="Find or create…" />
      {#each filterByQuery(tags, query, (tag) => tag) as tag (tag)}
        <MenuItem value={tag} label={tag} checked={picked.includes(tag)} onSelect={() => toggle(tag)} />
      {/each}
      {#if canCreate(query, tags)}
        <MenuItem value="create" label={createItemLabel(query)} icon={plus} closeOnClick={false} onSelect={create} />
      {/if}
    </DropdownContent>
  </DropdownMenu>
</div>
