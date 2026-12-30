import { View } from "nsh";
import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
  CommandMenuTabs,
  Surface,
  type CommandMenuItemData,
} from "zerx-ui-nsh";
import { icons, panel } from "./shared";

const items: CommandMenuItemData[] = [
  { value: "roadmap", label: "Roadmap", action: "Open document", icon: icons.file },
  { value: "brand", label: "Brand assets", action: "Open folder", icon: icons.folder },
  { value: "ada", label: "Ada Okafor", action: "View profile", icon: icons.user },
];

const tabs = [
  { value: "all", label: "All" },
  { value: "starred", label: "Starred" },
];

const hints = [
  { label: "Preview", keys: "space" },
  { label: "Open in new tab", keys: "mod+enter" },
];

export default function FooterHints() {
  return (
    <View class="w-full items-center gap-4">
      <Surface offset={2} class={panel}>
        <CommandMenu items={items}>
          <CommandMenuInput placeholder="Default hints…" />
          <CommandMenuTabs tabs={tabs} />
          <CommandMenuList>
            <CommandMenuEmpty>Nothing found</CommandMenuEmpty>
          </CommandMenuList>
          <CommandMenuFooter />
        </CommandMenu>
      </Surface>
      <Surface offset={2} class={panel}>
        <CommandMenu items={items}>
          <CommandMenuInput placeholder="Custom hints…" />
          <CommandMenuList>
            <CommandMenuEmpty>Nothing found</CommandMenuEmpty>
          </CommandMenuList>
          <CommandMenuFooter hints={hints} />
        </CommandMenu>
      </Surface>
    </View>
  );
}
