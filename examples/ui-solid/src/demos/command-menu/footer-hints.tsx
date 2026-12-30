import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
  CommandMenuTabs,
  type CommandMenuItemData,
} from "@zerx-ui/solid";
import { icons, panel, withIcon } from "./shared.ts";

const items: CommandMenuItemData[] = [
  withIcon({ value: "roadmap", label: "Roadmap", action: "Open document" }, icons.file),
  withIcon({ value: "brand", label: "Brand assets", action: "Open folder" }, icons.folder),
  withIcon({ value: "ada", label: "Ada Okafor", action: "View profile" }, icons.user),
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
    <div style={{ display: "flex", "flex-direction": "column", "align-items": "center", gap: "16px", width: "100%" }}>
      <div style={panel}>
        <CommandMenu items={items}>
          <CommandMenuInput placeholder="Default hints…" />
          <CommandMenuTabs tabs={tabs} />
          <CommandMenuList>
            <CommandMenuEmpty>Nothing found</CommandMenuEmpty>
          </CommandMenuList>
          <CommandMenuFooter />
        </CommandMenu>
      </div>
      <div style={panel}>
        <CommandMenu items={items}>
          <CommandMenuInput placeholder="Custom hints…" />
          <CommandMenuList>
            <CommandMenuEmpty>Nothing found</CommandMenuEmpty>
          </CommandMenuList>
          <CommandMenuFooter hints={hints} />
        </CommandMenu>
      </div>
    </div>
  );
}
