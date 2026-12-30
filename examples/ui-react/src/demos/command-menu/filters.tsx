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
} from "@zerx-ui/react";
import { useState } from "react";
import { icons, panel } from "./shared.ts";

const files: (CommandMenuItemData & { kind: string; edited: number })[] = [
  { value: "roadmap", label: "Roadmap", kind: "document", edited: 2, icon: icons.file },
  { value: "brand", label: "Brand assets", kind: "folder", edited: 9, icon: icons.folder },
  { value: "budget", label: "Budget", kind: "document", edited: 1, icon: icons.file },
  { value: "archive", label: "Archive", kind: "folder", edited: 30, icon: icons.folder },
  { value: "onboarding", label: "Onboarding", kind: "document", edited: 5, icon: icons.file },
];

export default function Filters() {
  const [kind, setKind] = useState("any");
  const [sort, setSort] = useState("recent");
  const items = files
    .filter((file) => kind === "any" || file.kind === kind)
    .sort((a, b) => (sort === "recent" ? a.edited - b.edited : a.label.localeCompare(b.label)));

  return (
    <div style={panel}>
      <CommandMenu items={items}>
        <CommandMenuInput placeholder="Search files…" />
        <CommandMenuFilters>
          <Select value={kind} onValueChange={setKind} size="compact">
            <SelectTrigger variant="borderless" aria-label="Type" />
            <SelectContent>
              <SelectItem value="any" label="Any type" />
              <SelectItem value="document" label="Documents" />
              <SelectItem value="folder" label="Folders" />
            </SelectContent>
          </Select>
          <Select value={sort} onValueChange={setSort} size="compact">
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
