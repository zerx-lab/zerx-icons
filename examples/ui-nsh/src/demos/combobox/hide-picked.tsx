import { View } from "nsh";
import { Combobox, ComboboxChips, ComboboxContent, ComboboxEmpty, ComboboxList } from "zerx-ui-nsh";

const teammates = ["Ada Okafor", "Ben Ruiz", "Chloe Martin", "Dmitri Novak", "Emi Tanaka"];

export default function HidePicked() {
  return (
    <View class="h-[408px] flex-row items-start justify-center">
      <Combobox items={teammates} multiple hideSelected defaultValue={["Ada Okafor"]}>
        <ComboboxChips ariaLabel="Reviewers" placeholder="Add a reviewer…" style={{ width: 320 }} />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty allSelected="Everyone is added">No teammate found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
    </View>
  );
}
