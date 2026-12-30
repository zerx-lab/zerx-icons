import { Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxList } from "@zerx-ui/react";
import { useState } from "react";

const countries = ["France", "Germany", "Japan", "Portugal", "Sweden"];

export default function ErrorDisabled() {
  const [country, setCountry] = useState("");

  return (
    <div style={{ display: "flex", flexDirection: "column", justifyContent: "flex-start", alignItems: "center", gap: 16, height: 428 }}>
      <Combobox items={countries} value={country} onValueChange={(next) => setCountry(next as string)} required>
        <ComboboxInput
          aria-label="Billing country"
          placeholder="Billing country…"
          error={country ? undefined : "Choose a country to continue."}
          style={{ width: 260 }}
        />
        <ComboboxContent>
          <ComboboxList />
          <ComboboxEmpty>No country found</ComboboxEmpty>
        </ComboboxContent>
      </Combobox>
      <Combobox items={countries} defaultValue="Japan" disabled>
        <ComboboxInput aria-label="Shipping country" style={{ width: 260 }} />
        <ComboboxContent>
          <ComboboxList />
        </ComboboxContent>
      </Combobox>
    </div>
  );
}
