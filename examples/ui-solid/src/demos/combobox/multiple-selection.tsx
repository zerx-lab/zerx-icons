import { Combobox, ComboboxChips, ComboboxContent, ComboboxEmpty, ComboboxList } from "@zerx-ui/solid";

const languages = ["TypeScript", "Rust", "Go", "Python", "Swift", "Kotlin", "Elixir", "Zig"];

export default function MultipleSelection() {
  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "388px" }}>
      <Combobox items={languages} multiple defaultValue={["TypeScript", "Rust"]}>
        <ComboboxChips aria-label="Languages" placeholder="Add a language…" clearable style={{ width: "320px" }} />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty>No language found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
    </div>
  );
}
