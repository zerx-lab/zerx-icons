import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteList,
  AutocompleteStatus,
} from "@zerx-ui/solid";

interface Props {
  icon?: boolean;
  clearable?: boolean;
  inlineComplete?: boolean;
  loading?: boolean;
  error?: boolean;
  disabled?: boolean;
}

const cities = ["Amsterdam", "Barcelona", "Berlin", "Copenhagen", "Lisbon", "London", "Porto", "Prague", "Vienna"];

const pin = () => (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path d="M12 21s-6-5.5-6-11a6 6 0 0 1 12 0c0 5.5-6 11-6 11zM12 8a2 2 0 1 1 0 4a2 2 0 1 1 0-4z" />
  </svg>
);

export default function Playground(props: Props) {
  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "428px" }}>
      <Autocomplete
        items={cities}
        inlineComplete={props.inlineComplete ?? true}
        loading={props.loading ?? false}
        disabled={props.disabled ?? false}
      >
        <AutocompleteInput
          aria-label="City"
          placeholder="Where to?"
          icon={(props.icon ?? true) && pin()}
          clearable={props.clearable ?? false}
          error={props.error ?? false}
          style={{ width: "280px" }}
        />
        <AutocompleteContent>
          <AutocompleteList />
          <AutocompleteEmpty>No city found</AutocompleteEmpty>
          <AutocompleteStatus loadingLabel="Searching…" />
        </AutocompleteContent>
      </Autocomplete>
    </div>
  );
}
