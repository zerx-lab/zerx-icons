import { Autocomplete, AutocompleteInput } from "@zerx-ui/solid";

export default function Disabled() {
  return (
    <Autocomplete items={[]} defaultValue="Lisbon" disabled>
      <AutocompleteInput aria-label="City" style={{ width: "280px" }} />
    </Autocomplete>
  );
}
