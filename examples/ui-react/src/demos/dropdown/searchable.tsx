import {
  Button,
  DropdownContent,
  DropdownEmpty,
  DropdownMenu,
  DropdownSearch,
  DropdownTrigger,
  MenuItem,
  filterByQuery,
} from "@zerx-ui/react";
import { useState } from "react";

const countries = [
  "Argentina",
  "Australia",
  "Brazil",
  "Canada",
  "Chile",
  "Denmark",
  "Egypt",
  "Finland",
  "France",
  "Germany",
  "India",
  "Italy",
  "Japan",
  "Kenya",
  "Mexico",
  "Norway",
  "Portugal",
  "Spain",
];

export default function Searchable() {
  const [query, setQuery] = useState("");
  const [country, setCountry] = useState("Japan");
  const matches = filterByQuery(countries, query, (name) => name);

  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 548 }}>
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">{country}</Button>
        </DropdownTrigger>
        <DropdownContent>
          <DropdownSearch value={query} onValueChange={setQuery} />
          {matches.map((name) => (
            <MenuItem key={name} value={name} label={name} checked={name === country} onSelect={() => setCountry(name)} />
          ))}
          {matches.length === 0 && <DropdownEmpty>No countries found</DropdownEmpty>}
        </DropdownContent>
      </DropdownMenu>
    </div>
  );
}
