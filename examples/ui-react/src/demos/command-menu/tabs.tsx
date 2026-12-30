import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
  CommandMenuTabs,
  type CommandMenuItemData,
} from "@zerx-ui/react";
import { useState } from "react";
import { icons, panel } from "./shared.ts";

const tabs = [
  { value: "all", label: "All" },
  { value: "files", label: "Files" },
  { value: "people", label: "People" },
];

const results: (CommandMenuItemData & { group: string })[] = [
  { value: "roadmap", label: "Roadmap.md", group: "Files", icon: icons.file },
  { value: "brand", label: "Brand assets", group: "Files", icon: icons.folder },
  { value: "notes", label: "Meeting notes", group: "Files", icon: icons.file },
  { value: "ada", label: "Ada Okafor", group: "People", icon: icons.user },
  { value: "ben", label: "Ben Ruiz", group: "People", icon: icons.user },
];

export default function Tabs() {
  const [tab, setTab] = useState("all");
  const items = tab === "all" ? results : results.filter((item) => item.group.toLowerCase() === tab);

  return (
    <div style={panel}>
      <CommandMenu items={items}>
        <CommandMenuInput placeholder="Search files and people…" />
        <CommandMenuTabs tabs={tabs} value={tab} onValueChange={setTab} />
        <CommandMenuList>
          <CommandMenuEmpty>Nothing found</CommandMenuEmpty>
        </CommandMenuList>
        <CommandMenuFooter />
      </CommandMenu>
    </div>
  );
}
