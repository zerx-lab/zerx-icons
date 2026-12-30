import { signal, View } from "nsh";
import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteList,
  AutocompleteStatus,
  Icon,
} from "zerx-ui-nsh";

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

const search = "M10.5 4a6.5 6.5 0 1 1 0 13a6.5 6.5 0 1 1 0-13zM15.2 15.2L20 20";

export default function AsyncSearch() {
  const query = signal("");
  const results = signal<string[]>([]);
  const loading = signal(false);
  let timer: number | undefined;

  // 模拟一次远程搜索。
  const run = (next: string) => {
    clearTimeout(timer);
    query.set(next);
    const needle = next.trim().toLowerCase();
    loading.set(needle !== "");
    if (!needle) {
      results.set([]);
      return;
    }
    timer = setTimeout(() => {
      results.set(packages.filter((name) => name.includes(needle)));
      loading.set(false);
    }, 600);
  };

  return (
    <View class="h-[388px] flex-row items-start justify-center">
      <Autocomplete
        items={results()}
        filter={null}
        value={query()}
        loading={loading()}
        onValueChange={(event) => run(event.value)}
      >
        <AutocompleteInput
          ariaLabel="Package"
          icon={<Icon d={search} />}
          placeholder="Search packages…"
          style={{ width: 280 }}
        />
        <AutocompleteContent>
          <AutocompleteList />
          <AutocompleteEmpty>No package found</AutocompleteEmpty>
          <AutocompleteStatus loadingLabel="Searching…" />
        </AutocompleteContent>
      </Autocomplete>
    </View>
  );
}
