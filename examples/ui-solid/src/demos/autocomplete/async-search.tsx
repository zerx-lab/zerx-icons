import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteList,
  AutocompleteStatus,
} from "@zerx-ui/solid";
import { batch, createEffect, createSignal, onCleanup } from "solid-js";

const packages = ["astro", "react", "react-dom", "react-router", "redux", "remix", "rollup", "svelte", "vite", "vitest", "vue"];

const search = () => (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path d="M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20" />
  </svg>
);

export default function AsyncSearch() {
  const [query, setQuery] = createSignal("");
  const [results, setResults] = createSignal<string[]>([]);
  const [loading, setLoading] = createSignal(false);

  // 模拟一次远程搜索。
  createEffect(() => {
    const needle = query().trim().toLowerCase();
    if (!needle) return;
    const timer = setTimeout(() => {
      batch(() => {
        setResults(packages.filter((name) => name.includes(needle)));
        setLoading(false);
      });
    }, 600);
    onCleanup(() => clearTimeout(timer));
  });

  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "388px" }}>
      <Autocomplete
        items={results()}
        filter={null}
        value={query()}
        loading={loading()}
        onValueChange={(next) => {
          setQuery(next);
          setLoading(next.trim() !== "");
          if (!next.trim()) setResults([]);
        }}
      >
        <AutocompleteInput
          aria-label="Package"
          icon={search()}
          placeholder="Search packages…"
          style={{ width: "280px" }}
        />
        <AutocompleteContent>
          <AutocompleteList />
          <AutocompleteEmpty>No package found</AutocompleteEmpty>
          <AutocompleteStatus loadingLabel="Searching…" />
        </AutocompleteContent>
      </Autocomplete>
    </div>
  );
}
