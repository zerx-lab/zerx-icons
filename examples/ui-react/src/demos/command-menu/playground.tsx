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
  type CommandMenuItemData,
} from "@zerx-ui/react";
import { useState } from "react";
import { icons, panel } from "./shared.ts";

interface Props {
  shortcut?: string;
  descriptions?: boolean;
  shortcuts?: boolean;
  suggestions?: boolean;
  tabs?: boolean;
  filters?: boolean;
  footer?: boolean;
}

const all: (CommandMenuItemData & { group: string })[] = [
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

export default function Playground({
  shortcut = "mod+k",
  descriptions = true,
  shortcuts = true,
  suggestions = true,
  tabs = true,
  filters = false,
  footer = true,
}: Props) {
  const [open, setOpen] = useState(false);
  const [tab, setTab] = useState("all");
  const [order, setOrder] = useState("default");
  const visible = all
    .filter((item) => !tabs || tab === "all" || item.group.toLowerCase() === tab)
    .map((item) => ({
      ...item,
      description: descriptions ? item.description : undefined,
      shortcut: shortcuts ? item.shortcut : undefined,
    }));
  if (filters && order === "name") visible.sort((a, b) => a.label.localeCompare(b.label));

  const sort = filters && (
    <CommandMenuFilters>
      <Select value={order} onValueChange={setOrder} size="compact">
        <SelectTrigger variant="borderless" aria-label="Sort by" />
        <SelectContent>
          <SelectItem value="default" label="Default order" />
          <SelectItem value="name" label="Name" />
        </SelectContent>
      </Select>
    </CommandMenuFilters>
  );
  const menu = (
    <CommandMenu items={visible} suggestions={suggestions ? recent : []}>
      <CommandMenuInput />
      {tabs ? (
        <CommandMenuTabs tabs={sections} value={tab} onValueChange={setTab}>
          {sort}
        </CommandMenuTabs>
      ) : (
        sort
      )}
      <CommandMenuList>
        <CommandMenuEmpty>No matching action</CommandMenuEmpty>
      </CommandMenuList>
      {footer && <CommandMenuFooter />}
    </CommandMenu>
  );

  return (
    <div style={{ display: "flex", flexDirection: "column", alignItems: "center", gap: 16, width: "100%" }}>
      <div style={panel}>{menu}</div>
      <Button variant="secondary" shortcut={shortcut} onClick={() => setOpen(true)}>
        Open in a dialog
      </Button>
      <CommandMenuDialog open={open} onOpenChange={setOpen} shortcut={shortcut}>
        {menu}
      </CommandMenuDialog>
    </div>
  );
}
