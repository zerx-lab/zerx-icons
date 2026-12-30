import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteItem,
  AutocompleteList,
  AutocompleteMatch,
} from "@zerx-ui/solid";
import { createSignal } from "solid-js";

const pages = [
  { value: "install", label: "Installation", group: "Getting started" },
  { value: "theming", label: "Theming", group: "Getting started" },
  { value: "button", label: "Button", group: "Components" },
  { value: "dialog", label: "Dialog", group: "Components" },
  { value: "select", label: "Select", group: "Components" },
  { value: "motion", label: "Motion tokens", group: "Foundations" },
];

export default function CustomRows() {
  const [query, setQuery] = createSignal("");

  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "388px" }}>
      <Autocomplete items={pages} value={query()} onValueChange={setQuery}>
        <AutocompleteInput aria-label="Documentation page" placeholder="Search the docs…" style={{ width: "320px" }} />
        <AutocompleteContent>
          <AutocompleteList
            renderItem={(item) => (
              <AutocompleteItem value={item.value}>
                <span style={{ display: "flex", "justify-content": "space-between", gap: "12px" }}>
                  <span>
                    <AutocompleteMatch text={item.label} query={query()} />
                  </span>
                  <span style={{ color: "var(--zx-muted-foreground)" }}>
                    {pages.find((page) => page.value === item.value)?.group}
                  </span>
                </span>
              </AutocompleteItem>
            )}
          />
          <AutocompleteEmpty>No page found</AutocompleteEmpty>
        </AutocompleteContent>
      </Autocomplete>
    </div>
  );
}
