import { View } from "nsh";
import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteList,
  AutocompleteStatus,
} from "zerx-ui-nsh";

const ingredients = [
  "Basil",
  "Bay leaf",
  "Black pepper",
  "Cardamom",
  "Cinnamon",
  "Clove",
  "Coriander",
  "Cumin",
  "Dill",
  "Fennel",
  "Ginger",
  "Nutmeg",
  "Oregano",
  "Paprika",
  "Rosemary",
  "Thyme",
];

export default function Limit() {
  return (
    <View class="h-[328px] flex-row items-start justify-center">
      <Autocomplete items={ingredients} limit={5}>
        <AutocompleteInput ariaLabel="Ingredient" placeholder="Add an ingredient…" style={{ width: 280 }} />
        <AutocompleteContent>
          <AutocompleteList />
          <AutocompleteEmpty>No ingredient found</AutocompleteEmpty>
          <AutocompleteStatus />
        </AutocompleteContent>
      </Autocomplete>
    </View>
  );
}
