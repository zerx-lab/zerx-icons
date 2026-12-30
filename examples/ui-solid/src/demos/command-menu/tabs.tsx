import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
  CommandMenuTabs,
  type CommandMenuItemData,
} from "@zerx-ui/solid";
import { createMemo, createSignal } from "solid-js";
import { icons, panel, withIcon } from "./shared.ts";

const tabs = [
  { value: "all", label: "All" },
  { value: "files", label: "Files" },
  { value: "people", label: "People" },
];

const results: (CommandMenuItemData & { group: string })[] = [
  withIcon({ value: "roadmap", label: "Roadmap.md", group: "Files" }, icons.file),
  withIcon({ value: "brand", label: "Brand assets", group: "Files" }, icons.folder),
  withIcon({ value: "notes", label: "Meeting notes", group: "Files" }, icons.file),
  withIcon({ value: "ada", label: "Ada Okafor", group: "People" }, icons.user),
  withIcon({ value: "ben", label: "Ben Ruiz", group: "People" }, icons.user),
];

export default function Tabs() {
  const [tab, setTab] = createSignal("all");
  const items = createMemo(() =>
    tab() === "all" ? results : results.filter((item) => item.group.toLowerCase() === tab()),
  );

  return (
    <div style={panel}>
      <CommandMenu items={items()}>
        <CommandMenuInput placeholder="Search files and people…" />
        <CommandMenuTabs tabs={tabs} value={tab()} onValueChange={setTab} />
        <CommandMenuList>
          <CommandMenuEmpty>Nothing found</CommandMenuEmpty>
        </CommandMenuList>
        <CommandMenuFooter />
      </CommandMenu>
    </div>
  );
}
