import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteList,
} from "@zerx-ui/react";

const cities = ["Amsterdam", "Barcelona", "Berlin", "Copenhagen", "Lisbon", "London", "Porto", "Prague", "Vienna"];

export default function Basic() {
  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 388 }}>
      <Autocomplete items={cities}>
        <AutocompleteInput aria-label="City" placeholder="Where to?" style={{ width: 280 }} />
        <AutocompleteContent>
          <AutocompleteList />
          <AutocompleteEmpty>No suggestion, your text is kept</AutocompleteEmpty>
        </AutocompleteContent>
      </Autocomplete>
    </div>
  );
}
