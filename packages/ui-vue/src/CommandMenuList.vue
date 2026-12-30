<script setup lang="ts">
import { commandMenuGroupAttrs, commandMenuHeadingAttrs, commandMenuListAttrs } from "@zerx-ui/core/command-menu";
import { useCommandMenu, type CommandMenuItemData } from "./command-menu.props.ts";
import CommandMenuItem from "./CommandMenuItem.vue";

defineOptions({ inheritAttrs: false });
defineSlots<{
  /** 排在各段之后,比如 `CommandMenuEmpty`。 */
  default?(): unknown;
  /** 自定义行。 */
  item?(props: { item: CommandMenuItemData }): unknown;
}>();

const menu = useCommandMenu();
</script>

<template>
  <div data-part="frame">
    <div data-part="viewport">
      <div v-bind="{ ...$attrs, ...commandMenuListAttrs(menu.id) }">
        <div data-part="highlight" aria-hidden="true"></div>
        <div
          v-for="(section, index) in menu.sections()"
          :key="section.heading ?? ''"
          v-bind="commandMenuGroupAttrs(menu.id, index, section.heading !== undefined)"
        >
          <div v-if="section.heading !== undefined" v-bind="commandMenuHeadingAttrs(menu.id, index)">
            {{ section.heading }}
          </div>
          <template v-for="item in section.items" :key="item.value">
            <slot name="item" :item="item">
              <CommandMenuItem
                :value="item.value"
                :label="item.label"
                :description="item.description"
                :shortcut="item.shortcut"
                :disabled="item.disabled"
                :destructive="item.destructive"
              >
                <template v-if="item.icon" #icon><component :is="item.icon" /></template>
              </CommandMenuItem>
            </slot>
          </template>
        </div>
        <slot />
      </div>
    </div>
    <div data-part="scrollbar" aria-hidden="true"><div data-part="thumb"></div></div>
  </div>
</template>
