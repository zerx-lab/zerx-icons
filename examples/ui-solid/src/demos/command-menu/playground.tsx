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
} from "@zerx-ui/solid";
import { createMemo, createSignal, Show } from "solid-js";
import { icons, panel, withIcon } from "./shared.ts";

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
  { value: "new-file", label: "New file", description: "In this project", shortcut: "mod+n", group: "Project", path: icons.file },
  { value: "search", label: "Search files", description: "By name or content", shortcut: "mod+shift+f", group: "Project", path: icons.search },
  { value: "invite", label: "Invite teammate", description: "By email", group: "Workspace", path: icons.user },
  { value: "theme", label: "Toggle theme", description: "Light or dark", shortcut: "mod+shift+l", group: "Workspace", path: icons.theme },
];

const sections = [
  { value: "all", label: "All" },
  { value: "project", label: "Project" },
  { value: "workspace", label: "Workspace" },
];

const recent = ["search", "theme"];

export default function Playground(props: Props) {
  const [open, setOpen] = createSignal(false);
  const [tab, setTab] = createSignal("all");
  const [order, setOrder] = createSignal("default");
  const shortcut = () => props.shortcut ?? "mod+k";
  const tabbed = () => props.tabs ?? true;
  const visible = createMemo(() => {
    const items = all
      .filter((item) => !tabbed() || tab() === "all" || item.group.toLowerCase() === tab())
      .map(({ path, ...item }) =>
        withIcon(
          {
            ...item,
            description: (props.descriptions ?? true) ? item.description : undefined,
            shortcut: (props.shortcuts ?? true) ? item.shortcut : undefined,
          },
          path,
        ),
      );
    if (props.filters && order() === "name") items.sort((a, b) => a.label.localeCompare(b.label));
    return items;
  });

  const sort = () => (
    <Show when={props.filters}>
      <CommandMenuFilters>
        <Select value={order()} onValueChange={setOrder} size="compact">
          <SelectTrigger variant="borderless" aria-label="Sort by" />
          <SelectContent>
            <SelectItem value="default" label="Default order" />
            <SelectItem value="name" label="Name" />
          </SelectContent>
        </Select>
      </CommandMenuFilters>
    </Show>
  );
  // 内嵌面板与对话框各画一份。
  const menu = () => (
    <CommandMenu items={visible()} suggestions={(props.suggestions ?? true) ? recent : []}>
      <CommandMenuInput />
      <Show when={tabbed()} fallback={sort()}>
        <CommandMenuTabs tabs={sections} value={tab()} onValueChange={setTab}>
          {sort()}
        </CommandMenuTabs>
      </Show>
      <CommandMenuList>
        <CommandMenuEmpty>No matching action</CommandMenuEmpty>
      </CommandMenuList>
      <Show when={props.footer ?? true}>
        <CommandMenuFooter />
      </Show>
    </CommandMenu>
  );

  return (
    <div style={{ display: "flex", "flex-direction": "column", "align-items": "center", gap: "16px", width: "100%" }}>
      <div style={panel}>{menu()}</div>
      <Button variant="secondary" shortcut={shortcut()} onClick={() => setOpen(true)}>
        Open in a dialog
      </Button>
      <CommandMenuDialog open={open()} onOpenChange={setOpen} shortcut={shortcut()}>
        {menu()}
      </CommandMenuDialog>
    </div>
  );
}
