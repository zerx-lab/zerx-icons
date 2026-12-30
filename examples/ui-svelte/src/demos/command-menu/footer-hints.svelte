<script lang="ts">
  import {
    CommandMenu,
    CommandMenuEmpty,
    CommandMenuFooter,
    CommandMenuInput,
    CommandMenuList,
    CommandMenuTabs,
    type CommandMenuItemData,
  } from "@zerx-ui/svelte";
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
</script>

<div style="display: flex; flex-direction: column; align-items: center; gap: 16px; width: 100%">
  <div style={panel}>
    <CommandMenu {items}>
      <CommandMenuInput placeholder="Default hints…" />
      <CommandMenuTabs {tabs} />
      <CommandMenuList>
        <CommandMenuEmpty>Nothing found</CommandMenuEmpty>
      </CommandMenuList>
      <CommandMenuFooter />
    </CommandMenu>
  </div>
  <div style={panel}>
    <CommandMenu {items}>
      <CommandMenuInput placeholder="Custom hints…" />
      <CommandMenuList>
        <CommandMenuEmpty>Nothing found</CommandMenuEmpty>
      </CommandMenuList>
      <CommandMenuFooter {hints} />
    </CommandMenu>
  </div>
</div>
