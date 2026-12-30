<script setup lang="ts">
import {
  CommandMenu,
  CommandMenuEmpty,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuItem,
  CommandMenuList,
  type CommandMenuItemData,
} from "@zerx-ui/vue";
import { icons, panel } from "./shared.ts";

const branches: CommandMenuItemData[] = [
  { value: "main", label: "main", description: "2 hours ago", icon: icons.branch, shortcut: "mod+1" },
  { value: "release", label: "release/2.4", description: "Yesterday", icon: icons.branch, shortcut: "mod+2" },
  { value: "menu", label: "feature/command-menu", description: "3 days ago", icon: icons.branch },
  { value: "scroll", label: "fix/scroll-fade", description: "Last week", icon: icons.branch },
];
</script>

<template>
  <div :style="panel">
    <CommandMenu :items="branches">
      <CommandMenuInput placeholder="Switch branch…" />
      <CommandMenuList>
        <template #item="{ item }">
          <CommandMenuItem :value="item.value" :label="item.label" :shortcut="item.shortcut">
            <template v-if="item.icon" #icon><component :is="item.icon" /></template>
            <span style="font-family: ui-monospace, monospace">{{ item.label }}</span>
            <span style="margin-inline-start: auto; color: var(--zx-muted-foreground)">{{ item.description }}</span>
          </CommandMenuItem>
        </template>
        <CommandMenuEmpty>No matching branch</CommandMenuEmpty>
      </CommandMenuList>
      <CommandMenuFooter />
    </CommandMenu>
  </div>
</template>
