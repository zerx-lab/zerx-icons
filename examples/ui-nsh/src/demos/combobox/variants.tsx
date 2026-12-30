import { View } from "nsh";
import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxList } from "zerx-ui-nsh";

const currencies = ["Euro", "US dollar", "Pound sterling", "Yen", "Swiss franc"];
const variants = ["bordered", "borderless"] as const;

export default function Variants() {
  return (
    <View class="h-[328px] flex-row flex-wrap items-start justify-center gap-4">
      {variants.map((variant) => (
        <Combobox items={currencies}>
          <ComboboxInput
            variant={variant}
            ariaLabel={`Currency, ${variant}`}
            placeholder="Currency…"
            style={{ width: 200 }}
          />
          <ComboboxContent>
            <ComboboxList />
            <ComboboxEmpty>No currency found</ComboboxEmpty>
          </ComboboxContent>
        </Combobox>
      ))}
    </View>
  );
}
