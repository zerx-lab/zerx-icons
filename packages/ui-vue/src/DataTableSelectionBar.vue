<script setup lang="ts">
import "@zerx-ui/core/styles/data-table.css";
import { selectionBarBehavior } from "@zerx-ui/core/data-table";
import { close } from "@zerx-ui/core/glyphs";
import { kbdGroupCaps } from "@zerx-ui/core/kbd";
import { computed, shallowRef, watch } from "vue";
import { Portal, useBehavior, usePresence } from "./adapter.ts";
import Button from "./Button.vue";
import type { CommandMenuItemData } from "./command-menu.props.ts";
import CommandMenu from "./CommandMenu.vue";
import CommandMenuDialog from "./CommandMenuDialog.vue";
import CommandMenuEmpty from "./CommandMenuEmpty.vue";
import CommandMenuFooter from "./CommandMenuFooter.vue";
import CommandMenuInput from "./CommandMenuInput.vue";
import CommandMenuItem from "./CommandMenuItem.vue";
import CommandMenuList from "./CommandMenuList.vue";
import { dataTableSelectionBarProps } from "./data-table.props.ts";
import Icon from "./Icon.vue";
import { useMac } from "./kbd.props.ts";
import Tooltip from "./Tooltip.vue";

const props = defineProps(dataTableSelectionBarProps);
const mac = useMac();

const count = computed(() => props.table.selectedTop.length);
// 退场期间保留最后的数字。
const shown = shallowRef(count.value);
watch(count, (next) => {
  if (next > 0) shown.value = next;
});
const inView = shallowRef(false);
const menu = shallowRef(false);
let byPointer = false;
const presence = usePresence(
  () => count.value > 0 && inView.value,
  () => ({ kind: "popup", tier: "moderate", side: "top", distance: 8 }),
);
const bar = useBehavior(
  selectionBarBehavior,
  () => ({
    anchor: () => props.table.wiring.element,
    onVisibleChange: (visible: boolean) => (inView.value = visible),
    count: shown.value,
  }),
  () => count.value > 0 || presence.mounted.value,
);

const items = computed<CommandMenuItemData[] | undefined>(() => {
  const actions = props.actions;
  return typeof actions === "function" ? actions(props.table.selectedTop.map((node) => node.row) as never[]) : actions;
});
const noun = computed(() => (shown.value === 1 ? "row" : "rows"));
const digits = computed(() => [...String(shown.value)]);

function setMenuOpen(next: boolean): void {
  menu.value = next;
  if (next || !byPointer) return;
  byPointer = false;
  // 鼠标打开的:焦点回表格当前的行,不回 Actions 按钮。
  requestAnimationFrame(() =>
    requestAnimationFrame(() => props.table.wiring.element?.querySelector<HTMLElement>('tbody tr[tabindex="0"]')?.focus()),
  );
}
function openMenu(event: MouseEvent): void {
  byPointer = event.detail > 0;
  menu.value = true;
}
function onKeydown(event: KeyboardEvent): void {
  if (event.key !== "Escape" || menu.value) return;
  event.preventDefault();
  event.stopPropagation();
  props.table.clearSelection();
}
</script>

<template>
  <Portal v-if="count > 0 || presence.mounted.value">
    <div class="zx-data-table-selection" :data-zx-size="props.size" :ref="bar.ref">
      <div
        v-if="presence.mounted.value"
        data-part="bar"
        role="toolbar"
        aria-label="Selected rows"
        :ref="presence.ref"
        @keydown="onKeydown"
      >
        <span data-part="count" aria-hidden="true">
          <span v-for="(digit, index) in digits" :key="digits.length - index" data-part="digit">{{ digit }}</span>{{ " selected" }}
        </span>
        <span data-part="sr" aria-live="polite">{{ shown }} selected</span>
        <Button v-if="items" variant="ghost" :shortcut="props.shortcut ? kbdGroupCaps(props.shortcut, mac) : undefined" @click="openMenu">Actions</Button>
        <Tooltip content="Clear selection" shortcut="escape">
          <Button variant="ghost" size="icon" aria-label="Clear selection" @click="props.table.clearSelection()">
            <Icon :glyph="close" />
          </Button>
        </Tooltip>
      </div>
    </div>
    <CommandMenuDialog
      v-if="items"
      :open="menu"
      :shortcut="count > 0 ? props.shortcut : null"
      title="Selection actions"
      :description="`Actions for the ${shown} selected ${noun}.`"
      @open-change="setMenuOpen"
    >
      <CommandMenu :items="items">
        <CommandMenuInput :placeholder="props.placeholder ?? `Act on ${shown} ${noun}…`" />
        <CommandMenuList>
          <template #item="{ item }">
            <CommandMenuItem
              :value="item.value"
              :label="item.label"
              :destructive="item.destructive"
              :disabled="item.disabled"
              :on-select="item.onSelect"
            >
              <template v-if="item.icon" #icon><component :is="item.icon" /></template>
            </CommandMenuItem>
          </template>
        </CommandMenuList>
        <CommandMenuEmpty>No action matches.</CommandMenuEmpty>
        <CommandMenuFooter />
      </CommandMenu>
    </CommandMenuDialog>
  </Portal>
</template>
