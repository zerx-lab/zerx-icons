import {
  Autocomplete,
  AutocompleteContent,
  AutocompleteEmpty,
  AutocompleteInput,
  AutocompleteList,
  AutocompleteStatus,
} from "@zerx-ui/react";

interface Props {
  icon?: boolean;
  clearable?: boolean;
  inlineComplete?: boolean;
  loading?: boolean;
  error?: boolean;
  disabled?: boolean;
}

const cities = ["Amsterdam", "Barcelona", "Berlin", "Copenhagen", "Lisbon", "London", "Porto", "Prague", "Vienna"];

const pin = (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round">
    <path d="M12 21s-6-5.5-6-11a6 6 0 0 1 12 0c0 5.5-6 11-6 11zM12 8a2 2 0 1 1 0 4a2 2 0 1 1 0-4z" />
  </svg>
);

export default function Playground({
  icon = true,
  clearable = false,
  inlineComplete = true,
  loading = false,
  error = false,
  disabled = false,
}: Props) {
  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 428 }}>
      <Autocomplete items={cities} inlineComplete={inlineComplete} loading={loading} disabled={disabled}>
        <AutocompleteInput
          aria-label="City"
          placeholder="Where to?"
          icon={icon && pin}
          clearable={clearable}
          error={error}
          style={{ width: 280 }}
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
