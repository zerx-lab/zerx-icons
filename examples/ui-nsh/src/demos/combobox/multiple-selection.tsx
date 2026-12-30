import { View } from "nsh";
import { Combobox, ComboboxChips, ComboboxContent, ComboboxEmpty, ComboboxList } from "zerx-ui-nsh";

const languages = ["TypeScript", "Rust", "Go", "Python", "Swift", "Kotlin", "Elixir", "Zig"];

export default function MultipleSelection() {
  return (
    <View class="h-[388px] flex-row items-start justify-center">
      <Combobox items={languages} multiple defaultValue={["TypeScript", "Rust"]}>
        <ComboboxChips ariaLabel="Languages" placeholder="Add a language…" clearable style={{ width: 320 }} />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty>No language found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
    </View>
  );
}
