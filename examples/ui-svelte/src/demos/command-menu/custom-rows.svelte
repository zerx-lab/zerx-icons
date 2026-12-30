<script lang="ts">
  import {
    CommandMenu,
    CommandMenuEmpty,
    CommandMenuFooter,
    CommandMenuInput,
    CommandMenuItem,
    CommandMenuList,
    type CommandMenuItemData,
  } from "@zerx-ui/svelte";
  import { icons, panel } from "./shared.ts";

  const branches: CommandMenuItemData[] = [
    { value: "main", label: "main", description: "2 hours ago", icon: icons.branch, shortcut: "mod+1" },
    { value: "release", label: "release/2.4", description: "Yesterday", icon: icons.branch, shortcut: "mod+2" },
    { value: "menu", label: "feature/command-menu", description: "3 days ago", icon: icons.branch },
    { value: "scroll", label: "fix/scroll-fade", description: "Last week", icon: icons.branch },
  ];
</script>

<div style={panel}>
  <CommandMenu items={branches}>
    <CommandMenuInput placeholder="Switch branch…" />
    <CommandMenuList>
      {#snippet renderItem(item)}
        <CommandMenuItem value={item.value} label={item.label} icon={item.icon} shortcut={item.shortcut}>
          <span style="font-family: ui-monospace, monospace">{item.label}</span>
          <span style="margin-inline-start: auto; color: var(--zx-muted-foreground)">{item.description}</span>
        </CommandMenuItem>
      {/snippet}
      <CommandMenuEmpty>No matching branch</CommandMenuEmpty>
    </CommandMenuList>
    <CommandMenuFooter />
  </CommandMenu>
</div>
