import { View } from "nsh";
import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
  Surface,
  type CommandMenuItemData,
} from "zerx-ui-nsh";
import { icons, panel } from "./shared";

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
    <View class="w-full items-center">
      <Surface offset={2} class={panel}>
        <CommandMenu items={items}>
          <CommandMenuInput />
          <CommandMenuList>
            <CommandMenuEmpty>No matching action</CommandMenuEmpty>
          </CommandMenuList>
          <CommandMenuFooter />
        </CommandMenu>
      </Surface>
    </View>
  );
}
