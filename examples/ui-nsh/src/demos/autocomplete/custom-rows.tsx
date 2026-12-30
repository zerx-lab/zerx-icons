import { signal, Text, View } from "nsh";
import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteItem,
  AutocompleteList,
  AutocompleteMatch,
} from "zerx-ui-nsh";

const pages = [
  { value: "install", label: "Installation", group: "Getting started" },
  { value: "theming", label: "Theming", group: "Getting started" },
  { value: "button", label: "Button", group: "Components" },
  { value: "dialog", label: "Dialog", group: "Components" },
  { value: "select", label: "Select", group: "Components" },
  { value: "motion", label: "Motion tokens", group: "Foundations" },
];

export default function CustomRows() {
  const query = signal("");

  return (
    <View class="h-[388px] flex-row items-start justify-center">
      <Autocomplete
        items={pages.map(({ value, label }) => ({ value, label }))}
        value={query()}
        onValueChange={(event) => query.set(event.value)}
      >
        <AutocompleteInput ariaLabel="Documentation page" placeholder="Search the docs…" style={{ width: 320 }} />
        <AutocompleteContent>
          <AutocompleteList
            renderItem={(item) => (
              <AutocompleteItem value={item.value}>
                <View class="flex-1 flex-row justify-between gap-3">
                  <AutocompleteMatch text={item.label ?? item.value} query={query()} />
                  <Text class="text-muted-foreground">{pages.find((page) => page.value === item.value)?.group}</Text>
                </View>
              </AutocompleteItem>
            )}
          />
          <AutocompleteEmpty>No page found</AutocompleteEmpty>
        </AutocompleteContent>
      </Autocomplete>
    </View>
  );
}
