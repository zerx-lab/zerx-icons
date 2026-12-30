import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteItem,
  AutocompleteList,
  AutocompleteMatch,
} from "@zerx-ui/react";
import { useState } from "react";

const pages = [
  { value: "install", label: "Installation", group: "Getting started" },
  { value: "theming", label: "Theming", group: "Getting started" },
  { value: "button", label: "Button", group: "Components" },
  { value: "dialog", label: "Dialog", group: "Components" },
  { value: "select", label: "Select", group: "Components" },
  { value: "motion", label: "Motion tokens", group: "Foundations" },
];

export default function CustomRows() {
  const [query, setQuery] = useState("");

  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 388 }}>
      <Autocomplete items={pages} value={query} onValueChange={setQuery}>
        <AutocompleteInput aria-label="Documentation page" placeholder="Search the docs…" style={{ width: 320 }} />
        <AutocompleteContent>
          <AutocompleteList
            renderItem={(item) => (
              <AutocompleteItem value={item.value}>
                <span style={{ display: "flex", justifyContent: "space-between", gap: 12 }}>
                  <span>
                    <AutocompleteMatch text={item.label} query={query} />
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
