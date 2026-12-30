<script setup lang="ts">
import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteList,
  AutocompleteStatus,
} from "@zerx-ui/vue";
import { ref, watch } from "vue";

const packages = ["astro", "react", "react-dom", "react-router", "redux", "remix", "rollup", "svelte", "vite", "vitest", "vue"];

const query = ref("");
const results = ref<string[]>([]);
const loading = ref(false);

// 模拟一次远程搜索。
watch(query, (next, _previous, onCleanup) => {
  const needle = next.trim().toLowerCase();
  if (!needle) return;
  const timer = setTimeout(() => {
    results.value = packages.filter((name) => name.includes(needle));
    loading.value = false;
  }, 600);
  onCleanup(() => clearTimeout(timer));
});

function search(next: string): void {
  query.value = next;
  loading.value = next.trim() !== "";
  if (!next.trim()) results.value = [];
}
</script>

<template>
  <div style="display: flex; justify-content: center; align-items: flex-start; height: 388px">
    <Autocomplete :items="results" :filter="null" :value="query" :loading="loading" @value-change="search">
      <AutocompleteInput aria-label="Package" placeholder="Search packages…" style="width: 280px">
        <template #icon>
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
            <path d="M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20" />
          </svg>
        </template>
      </AutocompleteInput>
      <AutocompleteContent>
        <AutocompleteList />
        <AutocompleteEmpty>No package found</AutocompleteEmpty>
        <AutocompleteStatus loading-label="Searching…" />
      </AutocompleteContent>
    </Autocomplete>
  </div>
</template>
