import {
  Button,
  DropdownContent,
  DropdownEmpty,
  DropdownMenu,
  DropdownSearch,
  DropdownTrigger,
  filterByQuery,
  MenuItem,
} from "@zerx-ui/solid";
import { createMemo, createSignal, For, Show } from "solid-js";

const labels = ["Accessibility", "Bug", "Design", "Documentation", "Enhancement", "Performance", "Question", "Security"];

export default function SearchableMultiple() {
  const [query, setQuery] = createSignal("");
  const [picked, setPicked] = createSignal(["Bug"]);
  const matches = createMemo(() => filterByQuery(labels, query(), (label) => label));
  const toggle = (label: string) =>
    setPicked(picked().includes(label) ? picked().filter((other) => other !== label) : [...picked(), label]);

  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "448px" }}>
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">Labels ({picked().length})</Button>
        </DropdownTrigger>
        <DropdownContent multiple>
          <DropdownSearch value={query()} onValueChange={setQuery} placeholder="Search labels…" />
          <For each={matches()}>
            {(label) => (
              <MenuItem value={label} label={label} checked={picked().includes(label)} onSelect={() => toggle(label)} />
            )}
          </For>
          <Show when={matches().length === 0}>
            <DropdownEmpty>No labels found</DropdownEmpty>
          </Show>
        </DropdownContent>
      </DropdownMenu>
    </div>
  );
}
