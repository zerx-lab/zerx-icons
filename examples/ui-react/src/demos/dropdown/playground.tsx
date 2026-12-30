import {
  Button,
  Dropdown,
  DropdownContent,
  DropdownEmpty,
  DropdownLabel,
  DropdownMenu,
  DropdownSearch,
  DropdownSeparator,
  DropdownSub,
  DropdownSubContent,
  DropdownSubTrigger,
  DropdownTrigger,
  MenuItem,
  canCreate,
  createItemLabel,
  filterByQuery,
} from "@zerx-ui/react";
import { useState } from "react";

interface Props {
  mode?: "menu" | "inline";
  selection?: "single" | "multiple" | "none";
  search?: boolean;
  creatable?: boolean;
  icons?: boolean;
  groups?: boolean;
  disabledRow?: boolean;
  submenu?: boolean;
}

function Icon({ d }: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round">
      <path d={d} />
    </svg>
  );
}

const file = <Icon d="M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18" />;
const plus = <Icon d="M12 5v14M5 12h14" />;

export default function Playground({
  mode = "menu",
  selection = "single",
  search = false,
  creatable = false,
  icons = true,
  groups = false,
  disabledRow = false,
  submenu = true,
}: Props) {
  const [items, setItems] = useState(["Overview", "Activity", "Members", "Settings"]);
  const [picked, setPicked] = useState(["Overview"]);
  const [query, setQuery] = useState("");
  const multiple = selection === "multiple";
  const matches = search ? filterByQuery(items, query, (item) => item) : items;
  const create = search && creatable && canCreate(query, items);

  function pick(item: string) {
    if (!multiple) setPicked([item]);
    else setPicked(picked.includes(item) ? picked.filter((other) => other !== item) : [...picked, item]);
  }

  const rows = (
    <>
      {groups && <DropdownLabel>Workspace</DropdownLabel>}
      {matches.map((item, index) => (
        <MenuItem
          key={item}
          value={item}
          label={item}
          icon={icons && file}
          checked={selection === "none" ? undefined : picked.includes(item)}
          disabled={disabledRow && index === 1}
          onSelect={() => pick(item)}
        />
      ))}
      {create && (
        <MenuItem
          value="create"
          label={createItemLabel(query)}
          icon={plus}
          closeOnClick={!multiple}
          onSelect={() => {
            const item = query.trim();
            setItems([...items, item]);
            setPicked(multiple ? [...picked, item] : [item]);
            setQuery("");
          }}
        />
      )}
      {matches.length === 0 && !create && <DropdownEmpty>No results</DropdownEmpty>}
      {submenu && (
        <>
          <DropdownSeparator />
          {groups && <DropdownLabel>More</DropdownLabel>}
          <DropdownSub>
            <DropdownSubTrigger value="share" label="Share" icon={icons && <Icon d="M12 4v12M7 9l5-5 5 5M5 20h14" />} />
            <DropdownSubContent>
              <MenuItem value="link" label="Copy link" />
              <MenuItem value="email" label="Email" />
            </DropdownSubContent>
          </DropdownSub>
        </>
      )}
    </>
  );
  const field = search && <DropdownSearch value={query} onValueChange={setQuery} />;

  if (mode === "inline") {
    return (
      <Dropdown aria-label="Pages" multiple={multiple}>
        {field}
        {rows}
      </Dropdown>
    );
  }
  return (
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 548 }}>
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">Open menu</Button>
        </DropdownTrigger>
        <DropdownContent multiple={multiple}>
          {field}
          {rows}
        </DropdownContent>
      </DropdownMenu>
    </div>
  );
}
