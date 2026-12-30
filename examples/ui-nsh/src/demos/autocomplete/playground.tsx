import { View } from "nsh";
import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteList,
  AutocompleteStatus,
  Icon,
} from "zerx-ui-nsh";

interface Props {
  icon?: boolean;
  clearable?: boolean;
  inlineComplete?: boolean;
  loading?: boolean;
  error?: boolean;
  disabled?: boolean;
}

const cities = ["Amsterdam", "Barcelona", "Berlin", "Copenhagen", "Lisbon", "London", "Porto", "Prague", "Vienna"];

const pin = "M12 21s-6-5.5-6-11a6 6 0 0 1 12 0c0 5.5-6 11-6 11zM12 8a2 2 0 1 1 0 4a2 2 0 1 1 0-4z";

export default function Playground(props: Props) {
  return (
    <View class="h-[428px] flex-row items-start justify-center">
      <Autocomplete
        items={cities}
        inlineComplete={props.inlineComplete ?? true}
        loading={props.loading ?? false}
        disabled={props.disabled ?? false}
      >
        <AutocompleteInput
          ariaLabel="City"
          placeholder="Where to?"
          icon={(props.icon ?? true) ? <Icon d={pin} /> : undefined}
          clearable={props.clearable ?? false}
          error={props.error ?? false}
          style={{ width: 280 }}
        />
        <AutocompleteContent>
          <AutocompleteList />
          <AutocompleteEmpty>No city found</AutocompleteEmpty>
          <AutocompleteStatus loadingLabel="Searching…" />
        </AutocompleteContent>
      </Autocomplete>
    </View>
  );
}
