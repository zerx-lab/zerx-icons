import {
  Button,
  DropdownContent,
  DropdownMenu,
  DropdownSearch,
  DropdownTrigger,
  MenuItem,
  canCreate,
  createItemLabel,
  filterByQuery,
} from "@zerx-ui/react";
import { useState } from "react";

const plus = (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round">
    <path d="M12 5v14M5 12h14" />
  </svg>
);

export default function CreateFromQuery() {
  const [tags, setTags] = useState(["Design", "Engineering", "Marketing", "Research", "Sales"]);
  const [picked, setPicked] = useState(["Design"]);
  const [query, setQuery] = useState("");

  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 508 }}>
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">Tags ({picked.length})</Button>
        </DropdownTrigger>
        <DropdownContent multiple>
          <DropdownSearch value={query} onValueChange={setQuery} placeholder="Find or create…" />
          {filterByQuery(tags, query, (tag) => tag).map((tag) => (
            <MenuItem
              key={tag}
              value={tag}
              label={tag}
              checked={picked.includes(tag)}
              onSelect={() => setPicked(picked.includes(tag) ? picked.filter((other) => other !== tag) : [...picked, tag])}
            />
          ))}
          {canCreate(query, tags) && (
            <MenuItem
              value="create"
              label={createItemLabel(query)}
              icon={plus}
              closeOnClick={false}
              onSelect={() => {
                const tag = query.trim();
                setTags([...tags, tag]);
                setPicked([...picked, tag]);
                setQuery("");
              }}
            />
          )}
        </DropdownContent>
      </DropdownMenu>
    </div>
  );
}
