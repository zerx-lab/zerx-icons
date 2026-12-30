import { signal, View } from "nsh";
import { Combobox, ComboboxChips, ComboboxContent, ComboboxEmpty, ComboboxList } from "zerx-ui-nsh";

export default function CreateFromQuery() {
  const labels = signal(["Bug", "Feature", "Design", "Docs"]);

  return (
    <View class="h-[408px] flex-row items-start justify-center">
      <Combobox
        items={labels()}
        multiple
        defaultValue={["Bug"]}
        onCreate={(query) => {
          labels.update((list) => [...list, query]);
          return { value: query, label: query };
        }}
      >
        <ComboboxChips ariaLabel="Labels" placeholder="Add a label…" style={{ width: 320 }} />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty>No label found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
    </View>
  );
}
