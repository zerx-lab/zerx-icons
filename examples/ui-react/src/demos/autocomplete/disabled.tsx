import { Autocomplete, AutocompleteInput } from "@zerx-ui/react";

export default function Disabled() {
  return (
    <Autocomplete items={[]} defaultValue="Lisbon" disabled>
      <AutocompleteInput aria-label="City" style={{ width: 280 }} />
    </Autocomplete>
  );
}
