import { View } from "nsh";
import { Autocomplete, AutocompleteInput } from "zerx-ui-nsh";

export default function Disabled() {
  return (
    <View class="flex-row justify-center">
      <Autocomplete items={[]} defaultValue="Lisbon" disabled>
        <AutocompleteInput ariaLabel="City" style={{ width: 280 }} />
      </Autocomplete>
    </View>
  );
}
