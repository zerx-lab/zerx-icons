import {
  Button,
  DropdownContent,
  DropdownEmpty,
  DropdownMenu,
  DropdownSearch,
  DropdownTrigger,
  filterByQuery,
  MenuItem,
} from "@zerx-ui/solid";
import { createMemo, createSignal, For, Show } from "solid-js";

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

export default function Searchable() {
  const [query, setQuery] = createSignal("");
  const [country, setCountry] = createSignal("Japan");
  const matches = createMemo(() => filterByQuery(countries, query(), (name) => name));

  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "548px" }}>
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">{country()}</Button>
        </DropdownTrigger>
        <DropdownContent>
          <DropdownSearch value={query()} onValueChange={setQuery} />
          <For each={matches()}>
            {(name) => <MenuItem value={name} label={name} checked={name === country()} onSelect={() => setCountry(name)} />}
          </For>
          <Show when={matches().length === 0}>
            <DropdownEmpty>No countries found</DropdownEmpty>
          </Show>
        </DropdownContent>
      </DropdownMenu>
    </div>
  );
}
