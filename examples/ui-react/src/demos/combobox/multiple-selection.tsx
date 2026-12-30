import { Combobox, ComboboxChips, ComboboxContent, ComboboxEmpty, ComboboxList } from "@zerx-ui/react";

const languages = ["TypeScript", "Rust", "Go", "Python", "Swift", "Kotlin", "Elixir", "Zig"];

export default function MultipleSelection() {
  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 388 }}>
      <Combobox items={languages} multiple defaultValue={["TypeScript", "Rust"]}>
        <ComboboxChips aria-label="Languages" placeholder="Add a language…" clearable style={{ width: 320 }} />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty>No language found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
    </div>
  );
}
