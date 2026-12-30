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
  type CommandMenuItemData,
} from "@zerx-ui/solid";
import { createMemo, createSignal } from "solid-js";
import { icons, panel, withIcon } from "./shared.ts";

const files: (CommandMenuItemData & { kind: string; edited: number })[] = [
  withIcon({ value: "roadmap", label: "Roadmap", kind: "document", edited: 2 }, icons.file),
  withIcon({ value: "brand", label: "Brand assets", kind: "folder", edited: 9 }, icons.folder),
  withIcon({ value: "budget", label: "Budget", kind: "document", edited: 1 }, icons.file),
  withIcon({ value: "archive", label: "Archive", kind: "folder", edited: 30 }, icons.folder),
  withIcon({ value: "onboarding", label: "Onboarding", kind: "document", edited: 5 }, icons.file),
];

export default function Filters() {
  const [kind, setKind] = createSignal("any");
  const [sort, setSort] = createSignal("recent");
  const items = createMemo(() =>
    files
      .filter((file) => kind() === "any" || file.kind === kind())
      .sort((a, b) => (sort() === "recent" ? a.edited - b.edited : a.label.localeCompare(b.label))),
  );

  return (
    <div style={panel}>
      <CommandMenu items={items()}>
        <CommandMenuInput placeholder="Search files…" />
        <CommandMenuFilters>
          <Select value={kind()} onValueChange={setKind} size="compact">
            <SelectTrigger variant="borderless" aria-label="Type" />
            <SelectContent>
              <SelectItem value="any" label="Any type" />
              <SelectItem value="document" label="Documents" />
              <SelectItem value="folder" label="Folders" />
            </SelectContent>
          </Select>
          <Select value={sort()} onValueChange={setSort} size="compact">
            <SelectTrigger variant="borderless" aria-label="Sort by" />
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
    </div>
  );
}
