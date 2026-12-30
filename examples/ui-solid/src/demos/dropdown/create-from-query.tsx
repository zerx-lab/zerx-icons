import {
  Button,
  canCreate,
  createItemLabel,
  DropdownContent,
  DropdownMenu,
  DropdownSearch,
  DropdownTrigger,
  filterByQuery,
  MenuItem,
} from "@zerx-ui/solid";
import { createSignal, For, Show } from "solid-js";

function PlusIcon() {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
      <path d="M12 5v14M5 12h14" />
    </svg>
  );
}

export default function CreateFromQuery() {
  const [tags, setTags] = createSignal(["Design", "Engineering", "Marketing", "Research", "Sales"]);
  const [picked, setPicked] = createSignal(["Design"]);
  const [query, setQuery] = createSignal("");
  const toggle = (tag: string) =>
    setPicked(picked().includes(tag) ? picked().filter((other) => other !== tag) : [...picked(), tag]);
  const create = () => {
    const tag = query().trim();
    setTags([...tags(), tag]);
    setPicked([...picked(), tag]);
    setQuery("");
  };

  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "508px" }}>
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">Tags ({picked().length})</Button>
        </DropdownTrigger>
        <DropdownContent multiple>
          <DropdownSearch value={query()} onValueChange={setQuery} placeholder="Find or create…" />
          <For each={filterByQuery(tags(), query(), (tag) => tag)}>
            {(tag) => <MenuItem value={tag} label={tag} checked={picked().includes(tag)} onSelect={() => toggle(tag)} />}
          </For>
          <Show when={canCreate(query(), tags())}>
            <MenuItem
              value="create"
              label={createItemLabel(query())}
              icon={<PlusIcon />}
              closeOnClick={false}
              onSelect={create}
            />
          </Show>
        </DropdownContent>
      </DropdownMenu>
    </div>
  );
}
