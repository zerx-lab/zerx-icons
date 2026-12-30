import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteList,
  AutocompleteStatus,
} from "@zerx-ui/react";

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
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 328 }}>
      <Autocomplete items={ingredients} limit={5}>
        <AutocompleteInput aria-label="Ingredient" placeholder="Add an ingredient…" style={{ width: 280 }} />
        <AutocompleteContent>
          <AutocompleteList />
          <AutocompleteEmpty>No ingredient found</AutocompleteEmpty>
          <AutocompleteStatus />
        </AutocompleteContent>
      </Autocomplete>
    </div>
  );
}
