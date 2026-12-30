import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
  type CommandMenuItemData,
} from "@zerx-ui/react";
import { icons, panel } from "./shared.ts";

const items: CommandMenuItemData[] = [
  { value: "new", label: "New document", description: "Start from blank", shortcut: "mod+n", icon: icons.file },
  { value: "open", label: "Open document", description: "Recent and shared", shortcut: "mod+o", icon: icons.folder },
  {
    value: "find",
    label: "Find in workspace",
    description: "Every page",
    shortcut: "mod+shift+f",
    keywords: ["search", "grep"],
    icon: icons.search,
  },
  { value: "theme", label: "Switch theme", keywords: ["dark", "light"], icon: icons.theme },
  { value: "export", label: "Export as PDF", description: "Needs a paid plan", disabled: true, icon: icons.file },
];

export default function Details() {
  return (
    <div style={panel}>
      <CommandMenu items={items}>
        <CommandMenuInput />
        <CommandMenuList>
          <CommandMenuEmpty>No matching action</CommandMenuEmpty>
        </CommandMenuList>
        <CommandMenuFooter />
      </CommandMenu>
    </div>
  );
}
