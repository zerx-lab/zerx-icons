<script setup lang="ts">
import { commandMenuHints } from "@zerx-ui/core/command-menu";
import { computed } from "vue";
import { commandMenuFooterProps, useCommandMenu } from "./command-menu.props.ts";
import KbdGroup from "./KbdGroup.vue";

const props = defineProps(commandMenuFooterProps);
defineSlots<{ default?(): unknown }>();

const menu = useCommandMenu();
const item = computed(() =>
  props.hints ? undefined : menu.items().find((other) => other.value === menu.active()),
);
</script>

<template>
  <div data-part="footer">
    <slot>
      <span
        v-for="hint in props.hints ?? commandMenuHints({ tabs: menu.tabs(), dialog: menu.inDialog })"
        :key="hint.label"
        data-part="hint"
        >{{ hint.label }}<KbdGroup :keys="hint.keys"
      /></span>
      <span v-if="item" data-part="action">
        <span data-part="action-label">{{ item.action ?? item.label }}</span>
        <KbdGroup keys="enter" />
      </span>
    </slot>
  </div>
</template>
