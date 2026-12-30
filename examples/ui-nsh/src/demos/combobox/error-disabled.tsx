import { signal, View } from "nsh";
import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxList } from "zerx-ui-nsh";

const countries = ["France", "Germany", "Japan", "Portugal", "Sweden"];

export default function ErrorDisabled() {
  const country = signal("");

  return (
    <View class="h-[428px] items-center gap-4">
      <Combobox items={countries} value={country()} onValueChange={(event) => country.set(String(event.value))} required>
        <ComboboxInput
          ariaLabel="Billing country"
          placeholder="Billing country…"
          error={country() ? "" : "Choose a country to continue."}
          style={{ width: 260 }}
        />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty>No country found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
      <Combobox items={countries} defaultValue="Japan" disabled>
        <ComboboxInput ariaLabel="Shipping country" style={{ width: 260 }} />
        <ComboboxContent>
          <ComboboxList />
        </ComboboxContent>
      </Combobox>
    </View>
  );
}
