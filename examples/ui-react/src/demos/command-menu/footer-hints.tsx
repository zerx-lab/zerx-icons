import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
  CommandMenuTabs,
  type CommandMenuItemData,
} from "@zerx-ui/react";
import { icons, panel } from "./shared.ts";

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
    <div style={{ display: "flex", flexDirection: "column", alignItems: "center", gap: 16, width: "100%" }}>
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
