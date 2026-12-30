import { Text, View } from "nsh";
import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuItem,
  CommandMenuList,
  Icon,
  Surface,
  type CommandMenuItemData,
} from "zerx-ui-nsh";
import { icons, panel } from "./shared";

const branches: CommandMenuItemData[] = [
  { value: "main", label: "main", description: "2 hours ago", icon: icons.branch, shortcut: "mod+1" },
  { value: "release", label: "release/2.4", description: "Yesterday", icon: icons.branch, shortcut: "mod+2" },
  { value: "menu", label: "feature/command-menu", description: "3 days ago", icon: icons.branch },
  { value: "scroll", label: "fix/scroll-fade", description: "Last week", icon: icons.branch },
];

export default function CustomRows() {
  return (
    <View class="w-full items-center">
      <Surface offset={2} class={panel}>
        <CommandMenu items={branches}>
          <CommandMenuInput placeholder="Switch branch…" />
          <CommandMenuList
            renderItem={(item) => (
              <CommandMenuItem
                value={item.value}
                label={item.label}
                icon={<Icon d={item.icon!} />}
                shortcut={item.shortcut ?? undefined}
              >
                <Text class="font-mono">{item.label}</Text>
                <Text class="ml-auto text-muted-foreground">{item.description}</Text>
              </CommandMenuItem>
            )}
          >
            <CommandMenuEmpty>No matching branch</CommandMenuEmpty>
          </CommandMenuList>
          <CommandMenuFooter />
        </CommandMenu>
      </Surface>
    </View>
  );
}
