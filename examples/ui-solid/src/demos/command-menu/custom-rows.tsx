import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuItem,
  CommandMenuList,
  type CommandMenuItemData,
} from "@zerx-ui/solid";
import { icons, panel, withIcon } from "./shared.ts";

const branches: CommandMenuItemData[] = [
  withIcon({ value: "main", label: "main", description: "2 hours ago", shortcut: "mod+1" }, icons.branch),
  withIcon({ value: "release", label: "release/2.4", description: "Yesterday", shortcut: "mod+2" }, icons.branch),
  withIcon({ value: "menu", label: "feature/command-menu", description: "3 days ago" }, icons.branch),
  withIcon({ value: "scroll", label: "fix/scroll-fade", description: "Last week" }, icons.branch),
];

export default function CustomRows() {
  return (
    <div style={panel}>
      <CommandMenu items={branches}>
        <CommandMenuInput placeholder="Switch branch…" />
        <CommandMenuList
          renderItem={(item) => (
            <CommandMenuItem value={item.value} label={item.label} icon={item.icon} shortcut={item.shortcut}>
              <span style={{ "font-family": "ui-monospace, monospace" }}>{item.label}</span>
              <span style={{ "margin-inline-start": "auto", color: "var(--zx-muted-foreground)" }}>
                {item.description}
              </span>
            </CommandMenuItem>
          )}
        >
          <CommandMenuEmpty>No matching branch</CommandMenuEmpty>
        </CommandMenuList>
        <CommandMenuFooter />
      </CommandMenu>
    </div>
  );
}
