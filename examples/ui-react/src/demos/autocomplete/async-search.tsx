import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteList,
  AutocompleteStatus,
} from "@zerx-ui/react";
import { useEffect, useState } from "react";

const packages = ["astro", "react", "react-dom", "react-router", "redux", "remix", "rollup", "svelte", "vite", "vitest", "vue"];

const search = (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round">
    <path d="M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20" />
  </svg>
);

export default function AsyncSearch() {
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<string[]>([]);
  const [loading, setLoading] = useState(false);

  // 模拟一次远程搜索。
  useEffect(() => {
    const needle = query.trim().toLowerCase();
    if (!needle) return;
    const timer = setTimeout(() => {
      setResults(packages.filter((name) => name.includes(needle)));
      setLoading(false);
    }, 600);
    return () => clearTimeout(timer);
  }, [query]);

  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 388 }}>
      <Autocomplete
        items={results}
        filter={null}
        value={query}
        loading={loading}
        onValueChange={(next) => {
          setQuery(next);
          setLoading(next.trim() !== "");
          if (!next.trim()) setResults([]);
        }}
      >
        <AutocompleteInput aria-label="Package" icon={search} placeholder="Search packages…" style={{ width: 280 }} />
        <AutocompleteContent>
          <AutocompleteList />
          <AutocompleteEmpty>No package found</AutocompleteEmpty>
          <AutocompleteStatus loadingLabel="Searching…" />
        </AutocompleteContent>
      </Autocomplete>
    </div>
  );
}
