<script lang="ts">
  import {
    Autocomplete,
    AutocompleteContent,
    AutocompleteEmpty,
    AutocompleteInput,
    AutocompleteItem,
    AutocompleteList,
    AutocompleteMatch,
  } from "@zerx-ui/svelte";

  const pages = [
    { value: "install", label: "Installation", group: "Getting started" },
    { value: "theming", label: "Theming", group: "Getting started" },
    { value: "button", label: "Button", group: "Components" },
    { value: "dialog", label: "Dialog", group: "Components" },
    { value: "select", label: "Select", group: "Components" },
    { value: "motion", label: "Motion tokens", group: "Foundations" },
  ];

  let query = $state("");
</script>

<div style="display: flex; justify-content: center; align-items: flex-start; height: 388px">
  <Autocomplete items={pages} bind:value={query}>
    <AutocompleteInput aria-label="Documentation page" placeholder="Search the docs…" style="width: 320px" />
    <AutocompleteContent>
      <AutocompleteList>
        {#snippet renderItem(item)}
          <AutocompleteItem value={item.value}>
            <span style="display: flex; justify-content: space-between; gap: 12px">
              <span><AutocompleteMatch text={item.label} {query} /></span>
              <span style="color: var(--zx-muted-foreground)">{pages.find((page) => page.value === item.value)?.group}</span>
            </span>
          </AutocompleteItem>
        {/snippet}
      </AutocompleteList>
      <AutocompleteEmpty>No page found</AutocompleteEmpty>
    </AutocompleteContent>
  </Autocomplete>
</div>
