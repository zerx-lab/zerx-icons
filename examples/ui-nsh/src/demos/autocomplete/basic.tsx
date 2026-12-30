import { View } from "nsh";
import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteList,
} from "zerx-ui-nsh";

const cities = ["Amsterdam", "Barcelona", "Berlin", "Copenhagen", "Lisbon", "London", "Porto", "Prague", "Vienna"];

export default function Basic() {
  return (
    <View class="h-[388px] flex-row items-start justify-center">
      <Autocomplete items={cities}>
        <AutocompleteInput ariaLabel="City" placeholder="Where to?" style={{ width: 280 }} />
        <AutocompleteContent>
          <AutocompleteList />
          <AutocompleteEmpty>No suggestion, your text is kept</AutocompleteEmpty>
        </AutocompleteContent>
      </Autocomplete>
    </View>
  );
}
