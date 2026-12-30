import { computed, signal, View } from "nsh";
import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFilters,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  Surface,
} from "zerx-ui-nsh";
import { icons, panel } from "./shared";

const files = [
  { value: "roadmap", label: "Roadmap", kind: "document", edited: 2, icon: icons.file },
  { value: "brand", label: "Brand assets", kind: "folder", edited: 9, icon: icons.folder },
  { value: "budget", label: "Budget", kind: "document", edited: 1, icon: icons.file },
  { value: "archive", label: "Archive", kind: "folder", edited: 30, icon: icons.folder },
  { value: "onboarding", label: "Onboarding", kind: "document", edited: 5, icon: icons.file },
];

export default function Filters() {
  const kind = signal("any");
  const sort = signal("recent");
  const items = computed(() =>
    files
      .filter((file) => kind() === "any" || file.kind === kind())
      .sort((a, b) => (sort() === "recent" ? a.edited - b.edited : a.label.localeCompare(b.label)))
      .map(({ value, label, icon }) => ({ value, label, icon })),
  );

  return (
    <View class="w-full items-center">
      <Surface offset={2} class={panel}>
        <CommandMenu items={items()}>
          <CommandMenuInput placeholder="Search files…" />
          <CommandMenuFilters>
            <Select value={kind()} onValueChange={(event) => kind.set(event.value)} size="compact">
              <SelectTrigger variant="borderless" ariaLabel="Type" />
              <SelectContent>
                <SelectItem value="any" label="Any type" />
                <SelectItem value="document" label="Documents" />
                <SelectItem value="folder" label="Folders" />
              </SelectContent>
            </Select>
            <Select value={sort()} onValueChange={(event) => sort.set(event.value)} size="compact">
              <SelectTrigger variant="borderless" ariaLabel="Sort by" />
              <SelectContent>
                <SelectItem value="recent" label="Last edited" />
                <SelectItem value="name" label="Name" />
              </SelectContent>
            </Select>
          </CommandMenuFilters>
          <CommandMenuList>
            <CommandMenuEmpty>No matching file</CommandMenuEmpty>
          </CommandMenuList>
          <CommandMenuFooter />
        </CommandMenu>
      </Surface>
    </View>
  );
}
