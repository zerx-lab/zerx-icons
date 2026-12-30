<script lang="ts">
  import {
    Autocomplete,
    AutocompleteContent,
    AutocompleteEmpty,
    AutocompleteInput,
    AutocompleteList,
    AutocompleteStatus,
  } from "@zerx-ui/svelte";

  const packages = [
    "astro",
    "react",
    "react-dom",
    "react-router",
    "redux",
    "remix",
    "rollup",
    "svelte",
    "vite",
    "vitest",
    "vue",
  ];

  let query = $state("");
  let results = $state<string[]>([]);
  let loading = $state(false);

  // 模拟一次远程搜索。
  $effect(() => {
    const needle = query.trim().toLowerCase();
    if (!needle) return;
    const timer = setTimeout(() => {
      results = packages.filter((name) => name.includes(needle));
      loading = false;
    }, 600);
    return () => clearTimeout(timer);
  });

  function search(next: string) {
    query = next;
    loading = next.trim() !== "";
    if (!next.trim()) results = [];
  }
</script>

{#snippet magnifier()}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path d="M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20" />
  </svg>
{/snippet}

<div style="display: flex; justify-content: center; align-items: flex-start; height: 388px">
  <Autocomplete items={results} filter={null} value={query} {loading} onValueChange={search}>
    <AutocompleteInput aria-label="Package" icon={magnifier} placeholder="Search packages…" style="width: 280px" />
    <AutocompleteContent>
      <AutocompleteList />
      <AutocompleteEmpty>No package found</AutocompleteEmpty>
      <AutocompleteStatus loadingLabel="Searching…" />
    </AutocompleteContent>
  </Autocomplete>
</div>
