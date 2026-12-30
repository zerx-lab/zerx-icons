import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
  type CommandMenuItemData,
} from "@zerx-ui/solid";
import { icons, panel, withIcon } from "./shared.ts";

const items: CommandMenuItemData[] = [
  withIcon({ value: "new", label: "New document", description: "Start from blank", shortcut: "mod+n" }, icons.file),
  withIcon(
    { value: "open", label: "Open document", description: "Recent and shared", shortcut: "mod+o" },
    icons.folder,
  ),
  withIcon(
    {
      value: "find",
      label: "Find in workspace",
      description: "Every page",
      shortcut: "mod+shift+f",
      keywords: ["search", "grep"],
    },
    icons.search,
  ),
  withIcon({ value: "theme", label: "Switch theme", keywords: ["dark", "light"] }, icons.theme),
  withIcon({ value: "export", label: "Export as PDF", description: "Needs a paid plan", disabled: true }, icons.file),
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
