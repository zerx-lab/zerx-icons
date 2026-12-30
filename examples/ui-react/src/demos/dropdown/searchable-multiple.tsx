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

const labels = ["Accessibility", "Bug", "Design", "Documentation", "Enhancement", "Performance", "Question", "Security"];

export default function SearchableMultiple() {
  const [query, setQuery] = useState("");
  const [picked, setPicked] = useState(["Bug"]);
  const matches = filterByQuery(labels, query, (label) => label);

  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 448 }}>
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">Labels ({picked.length})</Button>
        </DropdownTrigger>
        <DropdownContent multiple>
          <DropdownSearch value={query} onValueChange={setQuery} placeholder="Search labels…" />
          {matches.map((label) => (
            <MenuItem
              key={label}
              value={label}
              label={label}
              checked={picked.includes(label)}
              onSelect={() =>
                setPicked(picked.includes(label) ? picked.filter((other) => other !== label) : [...picked, label])
              }
            />
          ))}
          {matches.length === 0 && <DropdownEmpty>No labels found</DropdownEmpty>}
        </DropdownContent>
      </DropdownMenu>
    </div>
  );
}
