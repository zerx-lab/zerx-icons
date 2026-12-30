import { computed, signal, View } from "nsh";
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
  Icon,
  MenuItem,
} from "zerx-ui-nsh";
import { canCreate, createItemLabel, filterByQuery } from "./query";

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

const file = "M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18";

export default function Playground(props: Props) {
  const items = signal(["Overview", "Activity", "Members", "Settings"]);
  const picked = signal(["Overview"]);
  const query = signal("");
  const multiple = () => props.selection === "multiple";
  const search = () => props.search ?? false;
  const matches = computed(() => (search() ? filterByQuery(items(), query()) : items()));
  const create = () => search() && (props.creatable ?? false) && canCreate(query(), items());

  function pick(item: string) {
    if (!multiple()) picked.set([item]);
    else picked.update((list) => (list.includes(item) ? list.filter((other) => other !== item) : [...list, item]));
  }
  function add() {
    const item = query().trim();
    items.update((list) => [...list, item]);
    picked.update((list) => (multiple() ? [...list, item] : [item]));
    query.set("");
  }

  const content = () => (
    <>
      <If when={search()}>
        <DropdownSearch value={query()} onValueChange={(event) => query.set(event.value)} />
      </If>
      <If when={props.groups ?? false}>
        <DropdownLabel>Workspace</DropdownLabel>
      </If>
      <Each of={matches()}>
        {(item, index) => (
          <MenuItem
            value={item()}
            label={item()}
            icon={(props.icons ?? true) ? <Icon d={file} /> : undefined}
            checked={props.selection === "none" ? undefined : picked().includes(item())}
            disabled={(props.disabledRow ?? false) && index() === 1}
            onSelect={() => pick(item())}
          />
        )}
      </Each>
      <If when={create()}>
        <MenuItem
          value="create"
          label={createItemLabel(query())}
          icon={<Icon d="M12 5v14M5 12h14" />}
          closeOnClick={!multiple()}
          onSelect={add}
        />
      </If>
      <If when={matches().length === 0 && !create()}>
        <DropdownEmpty>No results</DropdownEmpty>
      </If>
      <If when={props.submenu ?? true}>
        <DropdownSeparator />
        <If when={props.groups ?? false}>
          <DropdownLabel>More</DropdownLabel>
        </If>
        <DropdownSub>
          <DropdownSubTrigger
            value="share"
            label="Share"
            icon={(props.icons ?? true) ? <Icon d="M12 4v12M7 9l5-5 5 5M5 20h14" /> : undefined}
          />
          <DropdownSubContent>
            <MenuItem value="link" label="Copy link" />
            <MenuItem value="email" label="Email" />
          </DropdownSubContent>
        </DropdownSub>
      </If>
    </>
  );

  return (
    <If
      when={props.mode === "inline"}
      else={
        <View class="flex-1 items-center">
          <DropdownMenu>
            <DropdownTrigger>
              <Button variant="secondary">Open menu</Button>
            </DropdownTrigger>
            <DropdownContent multiple={multiple()}>{content()}</DropdownContent>
          </DropdownMenu>
        </View>
      }
    >
      <Dropdown label="Pages" multiple={multiple()}>
        {content()}
      </Dropdown>
    </If>
  );
}
