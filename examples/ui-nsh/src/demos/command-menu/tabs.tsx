import { computed, signal, View } from "nsh";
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

const tabs = [
  { value: "all", label: "All" },
  { value: "files", label: "Files" },
  { value: "people", label: "People" },
];

const results: CommandMenuItemData[] = [
  { value: "roadmap", label: "Roadmap.md", group: "Files", icon: icons.file },
  { value: "brand", label: "Brand assets", group: "Files", icon: icons.folder },
  { value: "notes", label: "Meeting notes", group: "Files", icon: icons.file },
  { value: "ada", label: "Ada Okafor", group: "People", icon: icons.user },
  { value: "ben", label: "Ben Ruiz", group: "People", icon: icons.user },
];

export default function Tabs() {
  const tab = signal("all");
  const items = computed(() =>
    tab() === "all" ? results : results.filter((item) => item.group?.toLowerCase() === tab()),
  );

  return (
    <View class="w-full items-center">
      <Surface offset={2} class={panel}>
        <CommandMenu items={items()}>
          <CommandMenuInput placeholder="Search files and people…" />
          <CommandMenuTabs tabs={tabs} value={tab()} onValueChange={(event) => tab.set(event.value)} />
          <CommandMenuList>
            <CommandMenuEmpty>Nothing found</CommandMenuEmpty>
          </CommandMenuList>
          <CommandMenuFooter />
        </CommandMenu>
      </Surface>
    </View>
  );
}
