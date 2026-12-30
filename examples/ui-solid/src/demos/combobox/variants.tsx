import {
  Combobox,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxInput,
  ComboboxList,
  type ComboboxVariant,
} from "@zerx-ui/solid";
import { For } from "solid-js";

const currencies = ["Euro", "US dollar", "Pound sterling", "Yen", "Swiss franc"];
const variants: ComboboxVariant[] = ["bordered", "borderless"];

export default function Variants() {
  return (
    <div
      style={{
        display: "flex",
        "flex-wrap": "wrap",
        "justify-content": "center",
        "align-items": "flex-start",
        gap: "16px",
        height: "328px",
      }}
    >
      <For each={variants}>
        {(variant) => (
          <Combobox items={currencies}>
            <ComboboxInput
              variant={variant}
              aria-label={`Currency, ${variant}`}
              placeholder="Currency…"
              style={{ width: "200px" }}
            />
            <ComboboxContent>
              <ComboboxList />
              <ComboboxEmpty>No currency found</ComboboxEmpty>
            </ComboboxContent>
          </Combobox>
        )}
      </For>
    </div>
  );
}
