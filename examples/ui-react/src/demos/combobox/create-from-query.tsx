import { Combobox, ComboboxChips, ComboboxContent, ComboboxEmpty, ComboboxList } from "@zerx-ui/react";
import { useState } from "react";

export default function CreateFromQuery() {
  const [labels, setLabels] = useState(["Bug", "Feature", "Design", "Docs"]);

  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 408 }}>
      <Combobox
        items={labels}
        multiple
        defaultValue={["Bug"]}
        onCreate={(query) => {
          setLabels([...labels, query]);
          return { value: query, label: query };
        }}
      >
        <ComboboxChips aria-label="Labels" placeholder="Add a label…" style={{ width: 320 }} />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty>No label found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
    </div>
  );
}
