import { Combobox, ComboboxChips, ComboboxContent, ComboboxEmpty, ComboboxList } from "@zerx-ui/solid";
import { createSignal } from "solid-js";

export default function CreateFromQuery() {
  const [labels, setLabels] = createSignal(["Bug", "Feature", "Design", "Docs"]);

  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "408px" }}>
      <Combobox
        items={labels()}
        multiple
        defaultValue={["Bug"]}
        onCreate={(query) => {
          setLabels([...labels(), query]);
          return { value: query, label: query };
        }}
      >
        <ComboboxChips aria-label="Labels" placeholder="Add a label…" style={{ width: "320px" }} />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty>No label found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
    </div>
  );
}
