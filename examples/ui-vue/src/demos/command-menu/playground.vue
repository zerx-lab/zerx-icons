<script setup lang="ts">
import {
  Button,
  CommandMenu,
  CommandMenuDialog,
  CommandMenuEmpty,
  CommandMenuFilters,
  CommandMenuFooter,
  CommandMenuInput,
  CommandMenuList,
  CommandMenuTabs,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  type CommandMenuItemData,
} from "@zerx-ui/vue";
import { computed, ref, type FunctionalComponent } from "vue";
import { icons, panel } from "./shared.ts";

const props = withDefaults(
  defineProps<{
    shortcut?: string;
    descriptions?: boolean;
    shortcuts?: boolean;
    suggestions?: boolean;
    tabs?: boolean;
    filters?: boolean;
    footer?: boolean;
  }>(),
  { shortcut: "mod+k", descriptions: true, shortcuts: true, suggestions: true, tabs: true, footer: true },
);

const all: (CommandMenuItemData & { group: string })[] = [
  { value: "new-file", label: "New file", description: "In this project", shortcut: "mod+n", group: "Project", icon: icons.file },
  { value: "search", label: "Search files", description: "By name or content", shortcut: "mod+shift+f", group: "Project", icon: icons.search },
  { value: "invite", label: "Invite teammate", description: "By email", group: "Workspace", icon: icons.user },
  { value: "theme", label: "Toggle theme", description: "Light or dark", shortcut: "mod+shift+l", group: "Workspace", icon: icons.theme },
];

const sections = [
  { value: "all", label: "All" },
  { value: "project", label: "Project" },
  { value: "workspace", label: "Workspace" },
];

const recent = ["search", "theme"];

const open = ref(false);
const tab = ref("all");
const order = ref("default");
const visible = computed(() => {
  const items = all
    .filter((item) => !props.tabs || tab.value === "all" || item.group.toLowerCase() === tab.value)
    .map((item) => ({
      ...item,
      description: props.descriptions ? item.description : undefined,
      shortcut: props.shortcuts ? item.shortcut : undefined,
    }));
  if (props.filters && order.value === "name") items.sort((a, b) => a.label.localeCompare(b.label));
  return items;
});

/** 没有页签时筛选条直接排在输入框后面。 */
const Bare: FunctionalComponent = (_, { slots }) => slots.default?.();
/** 同一个菜单放两处:页面里和对话框里。 */
const places = ["panel", "dialog"] as const;
</script>

<template>
  <div style="display: flex; flex-direction: column; align-items: center; gap: 16px; width: 100%">
    <template v-for="place in places" :key="place">
      <Button v-if="place === 'dialog'" variant="secondary" :shortcut="props.shortcut" @click="open = true">
        Open in a dialog
      </Button>
      <component
        :is="place === 'panel' ? 'div' : CommandMenuDialog"
        v-bind="
          place === 'panel'
            ? { style: panel }
            : { open, shortcut: props.shortcut, onOpenChange: (next: boolean) => (open = next) }
        "
      >
        <CommandMenu :items="visible" :suggestions="props.suggestions ? recent : []">
          <CommandMenuInput />
          <component
            :is="props.tabs ? CommandMenuTabs : Bare"
            v-bind="props.tabs ? { tabs: sections, value: tab, onValueChange: (next: string) => (tab = next) } : {}"
          >
            <CommandMenuFilters v-if="props.filters">
              <Select v-model:value="order" size="compact">
                <SelectTrigger variant="borderless" aria-label="Sort by" />
                <SelectContent>
                  <SelectItem value="default" label="Default order" />
                  <SelectItem value="name" label="Name" />
                </SelectContent>
              </Select>
            </CommandMenuFilters>
          </component>
          <CommandMenuList>
            <CommandMenuEmpty>No matching action</CommandMenuEmpty>
          </CommandMenuList>
          <CommandMenuFooter v-if="props.footer" />
        </CommandMenu>
      </component>
    </template>
  </div>
</template>
