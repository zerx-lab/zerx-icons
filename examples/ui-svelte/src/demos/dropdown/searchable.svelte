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

  const countries = [
    "Argentina",
    "Australia",
    "Brazil",
    "Canada",
    "Chile",
    "Denmark",
    "Egypt",
    "Finland",
    "France",
    "Germany",
    "India",
    "Italy",
    "Japan",
    "Kenya",
    "Mexico",
    "Norway",
    "Portugal",
    "Spain",
  ];
  let query = $state("");
  let country = $state("Japan");
  const matches = $derived(filterByQuery(countries, query, (name) => name));
</script>

<div style="display: flex; justify-content: center; align-items: flex-start; height: 548px">
  <DropdownMenu>
    <DropdownTrigger>
      {#snippet child(props)}
        <Button {...props} variant="secondary">{country}</Button>
      {/snippet}
    </DropdownTrigger>
    <DropdownContent>
      <DropdownSearch bind:value={query} />
      {#each matches as name (name)}
        <MenuItem value={name} label={name} checked={name === country} onSelect={() => (country = name)} />
      {/each}
      {#if matches.length === 0}
        <DropdownEmpty>No countries found</DropdownEmpty>
      {/if}
    </DropdownContent>
  </DropdownMenu>
</div>
