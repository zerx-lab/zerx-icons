<script setup lang="ts">
import { sidebar as panelIcon } from "@zerx-ui/core/glyphs";
import { sidebarShortcut, sidebarTriggerAttrs, sidebarTriggerLabel } from "@zerx-ui/core/sidebar";
import { mergeProps } from "vue";
import Button from "./Button.vue";
import Icon from "./Icon.vue";
import { sidebarTriggerProps, useSidebarInternal } from "./sidebar.props.ts";
import Tooltip from "./Tooltip.vue";

defineOptions({ inheritAttrs: false });
const props = defineProps(sidebarTriggerProps);
const emit = defineEmits<{ click: [event: MouseEvent] }>();
defineSlots<{ default?(): unknown }>();

const sidebar = useSidebarInternal();
function onClick(event: MouseEvent): void {
  emit("click", event);
  if (!event.defaultPrevented) sidebar.toggleSidebar();
}
</script>

<template>
  <!-- 快捷键关闭时仍显示这一侧的默认键。 -->
  <Tooltip
    :content="sidebarTriggerLabel(sidebar.isMobile ? sidebar.openMobile : sidebar.open)"
    :shortcut="sidebar.shortcut ?? sidebarShortcut(sidebar.side, undefined) ?? undefined"
    side="bottom"
  >
    <Button
      v-bind="mergeProps($attrs, { ...sidebarTriggerAttrs({ side: sidebar.side }) }, { class: 'zx-sidebar-trigger' })"
      variant="ghost"
      :size="props.size"
      label="Toggle Sidebar"
      @click="onClick"
    >
      <slot><Icon :glyph="panelIcon" /></slot>
    </Button>
  </Tooltip>
</template>
