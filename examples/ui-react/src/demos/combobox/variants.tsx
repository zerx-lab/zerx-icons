import {
  Combobox,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxInput,
  ComboboxList,
  type ComboboxVariant,
} from "@zerx-ui/react";

const currencies = ["Euro", "US dollar", "Pound sterling", "Yen", "Swiss franc"];
const variants: ComboboxVariant[] = ["bordered", "borderless"];

export default function Variants() {
  return (
    <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "center", alignItems: "flex-start", gap: 16, height: 328 }}>
      {variants.map((variant) => (
        <Combobox key={variant} items={currencies}>
          <ComboboxInput
            variant={variant}
            aria-label={`Currency, ${variant}`}
            placeholder="Currency…"
            style={{ width: 200 }}
          />
          <ComboboxContent>
            <ComboboxList />
            <ComboboxEmpty>No currency found</ComboboxEmpty>
          </ComboboxContent>
        </Combobox>
      ))}
    </div>
  );
}
