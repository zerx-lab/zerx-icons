import { computed, signal, View } from "nsh";
import {
  Button,
  CommandMenu,
  CommandMenuDialog,
  CommandMenuEmpty,
  CommandMenuFilters,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
  CommandMenuTabs,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  Surface,
} from "zerx-ui-nsh";
import { icons, panel } from "./shared";

interface Props {
  shortcut?: string;
  descriptions?: boolean;
  shortcuts?: boolean;
  suggestions?: boolean;
  tabs?: boolean;
  filters?: boolean;
  footer?: boolean;
}

const all = [
  { value: "new-file", label: "New file", description: "In this project", shortcut: "mod+n", group: "Project", icon: icons.file },
  { value: "search", label: "Search files", description: "By name or content", shortcut: "mod+shift+f", group: "Project", icon: icons.search },
  { value: "invite", label: "Invite teammate", description: "By email", group: "Workspace", icon: icons.user },
  { value: "theme", label: "Toggle theme", description: "Light or dark", shortcut: "mod+shift+l", group: "Workspace", icon: icons.theme },
];

const sections = [
  { value: "all", label: "All" },
  { value: "project", label: "Project" },
  { value: "workspace", label: "Workspace" },
];

const recent = ["search", "theme"];

export default function Playground(props: Props) {
  const open = signal(false);
  const tab = signal("all");
  const order = signal("default");
  const tabs = () => props.tabs ?? true;
  const filters = () => props.filters ?? false;
  const visible = computed(() => {
    const items = all
      .filter((item) => !tabs() || tab() === "all" || item.group.toLowerCase() === tab())
      .map((item) => ({
        ...item,
        description: (props.descriptions ?? true) ? item.description : undefined,
        shortcut: (props.shortcuts ?? true) ? item.shortcut : undefined,
      }));
    if (filters() && order() === "name") items.sort((a, b) => a.label.localeCompare(b.label));
    return items;
  });

  const Sort = () => (
    <CommandMenuFilters>
      <Select value={order()} onValueChange={(event) => order.set(event.value)} size="compact">
        <SelectTrigger variant="borderless" ariaLabel="Sort by" />
        <SelectContent>
          <SelectItem value="default" label="Default order" />
          <SelectItem value="name" label="Name" />
        </SelectContent>
      </Select>
    </CommandMenuFilters>
  );
  const Menu = () => (
    <CommandMenu items={visible()} suggestions={(props.suggestions ?? true) ? recent : []}>
      <CommandMenuInput />
      <If when={tabs()}>
        <CommandMenuTabs tabs={sections} value={tab()} onValueChange={(event) => tab.set(event.value)}>
          <If when={filters()}>
            <Sort />
          </If>
        </CommandMenuTabs>
      </If>
      <If when={!tabs() && filters()}>
        <Sort />
      </If>
      <CommandMenuList>
        <CommandMenuEmpty>No matching action</CommandMenuEmpty>
      </CommandMenuList>
      <If when={props.footer ?? true}>
        <CommandMenuFooter />
      </If>
    </CommandMenu>
  );

  return (
    <View class="w-full items-center gap-4">
      <Surface offset={2} class={panel}>
        <Menu />
      </Surface>
      <Button variant="secondary" shortcut={props.shortcut ?? "mod+k"} onClick={() => open.set(true)}>
        Open in a dialog
      </Button>
      <CommandMenuDialog
        open={open()}
        onOpenChange={(event) => open.set(event.value)}
        shortcut={props.shortcut ?? "mod+k"}
      >
        <Menu />
      </CommandMenuDialog>
    </View>
  );
}
