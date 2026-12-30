import {
  Button,
  canCreate,
  createItemLabel,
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
  filterByQuery,
  MenuItem,
} from "@zerx-ui/solid";
import { createMemo, createSignal, For, mergeProps, Show } from "solid-js";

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

function Icon(props: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d={props.d} />
    </svg>
  );
}

const FILE = "M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18";
const PLUS = "M12 5v14M5 12h14";
const SHARE = "M12 4v12M7 9l5-5 5 5M5 20h14";

export default function Playground(input: Props) {
  const props = mergeProps(
    { mode: "menu" as const, selection: "single" as const, icons: true, submenu: true },
    input,
  );
  const [items, setItems] = createSignal(["Overview", "Activity", "Members", "Settings"]);
  const [picked, setPicked] = createSignal(["Overview"]);
  const [query, setQuery] = createSignal("");
  const multiple = () => props.selection === "multiple";
  const matches = createMemo(() => (props.search ? filterByQuery(items(), query(), (item) => item) : items()));
  const creating = () => props.search && props.creatable && canCreate(query(), items());

  function pick(item: string) {
    if (!multiple()) setPicked([item]);
    else setPicked(picked().includes(item) ? picked().filter((other) => other !== item) : [...picked(), item]);
  }

  function create() {
    const item = query().trim();
    setItems([...items(), item]);
    setPicked(multiple() ? [...picked(), item] : [item]);
    setQuery("");
  }

  const Rows = () => (
    <>
      <Show when={props.search}>
        <DropdownSearch value={query()} onValueChange={setQuery} />
      </Show>
      <Show when={props.groups}>
        <DropdownLabel>Workspace</DropdownLabel>
      </Show>
      <For each={matches()}>
        {(item, index) => (
          <MenuItem
            value={item}
            label={item}
            icon={props.icons && <Icon d={FILE} />}
            checked={props.selection === "none" ? undefined : picked().includes(item)}
            disabled={props.disabledRow && index() === 1}
            onSelect={() => pick(item)}
          />
        )}
      </For>
      <Show when={creating()}>
        <MenuItem
          value="create"
          label={createItemLabel(query())}
          icon={<Icon d={PLUS} />}
          closeOnClick={!multiple()}
          onSelect={create}
        />
      </Show>
      <Show when={matches().length === 0 && !creating()}>
        <DropdownEmpty>No results</DropdownEmpty>
      </Show>
      <Show when={props.submenu}>
        <DropdownSeparator />
        <Show when={props.groups}>
          <DropdownLabel>More</DropdownLabel>
        </Show>
        <DropdownSub>
          <DropdownSubTrigger value="share" label="Share" icon={props.icons && <Icon d={SHARE} />} />
          <DropdownSubContent>
            <MenuItem value="link" label="Copy link" />
            <MenuItem value="email" label="Email" />
          </DropdownSubContent>
        </DropdownSub>
      </Show>
    </>
  );

  return (
    <Show
      when={props.mode === "inline"}
      fallback={
        <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "548px" }}>
          <DropdownMenu>
            <DropdownTrigger>
              <Button variant="secondary">Open menu</Button>
            </DropdownTrigger>
            <DropdownContent multiple={multiple()}>
              <Rows />
            </DropdownContent>
          </DropdownMenu>
        </div>
      }
    >
      <Dropdown aria-label="Pages" multiple={multiple()}>
        <Rows />
      </Dropdown>
    </Show>
  );
}
