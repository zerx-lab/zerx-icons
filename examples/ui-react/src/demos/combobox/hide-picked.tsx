import { Combobox, ComboboxChips, ComboboxContent, ComboboxEmpty, ComboboxList } from "@zerx-ui/react";

const teammates = ["Ada Okafor", "Ben Ruiz", "Chloe Martin", "Dmitri Novak", "Emi Tanaka"];

export default function HidePicked() {
  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 408 }}>
      <Combobox items={teammates} multiple hideSelected defaultValue={["Ada Okafor"]}>
        <ComboboxChips aria-label="Reviewers" placeholder="Add a reviewer…" style={{ width: 320 }} />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty allSelected="Everyone is added">No teammate found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
    </div>
  );
}
