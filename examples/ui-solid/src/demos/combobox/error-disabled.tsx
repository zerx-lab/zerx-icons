import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxList } from "@zerx-ui/solid";
import { createSignal } from "solid-js";

const countries = ["France", "Germany", "Japan", "Portugal", "Sweden"];

export default function ErrorDisabled() {
  const [country, setCountry] = createSignal("");

  return (
    <div
      style={{
        display: "flex",
        "flex-direction": "column",
        "justify-content": "flex-start",
        "align-items": "center",
        gap: "16px",
        height: "428px",
      }}
    >
      <Combobox items={countries} value={country()} onValueChange={(next) => setCountry(next as string)} required>
        <ComboboxInput
          aria-label="Billing country"
          placeholder="Billing country…"
          error={country() ? undefined : "Choose a country to continue."}
          style={{ width: "260px" }}
        />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty>No country found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
      <Combobox items={countries} defaultValue="Japan" disabled>
        <ComboboxInput aria-label="Shipping country" style={{ width: "260px" }} />
        <ComboboxContent>
          <ComboboxList />
        </ComboboxContent>
      </Combobox>
    </div>
  );
}
