<script setup lang="ts">
import { sidebarAttrs, sidebarBehavior, sidebarPeekEdgeAttrs } from "@zerx-ui/core/sidebar";
import { mergeProps, shallowRef, watch } from "vue";
import { useBehavior } from "./adapter.ts";
import { sidebarProps, useSidebarInternal } from "./sidebar.props.ts";
import SidebarDrawer from "./SidebarDrawer.vue";
import SidebarPanel from "./SidebarPanel.vue";
import SidebarRail from "./SidebarRail.vue";

defineOptions({ inheritAttrs: false });
const props = defineProps(sidebarProps);
defineSlots<{ default?(): unknown }>();

const sidebar = useSidebarInternal();
watch(() => props.side, sidebar.setSide, { immediate: true });

// 跨过断点时先让桌面列淡出,再换成抽屉。
const gone = shallowRef(false);
const returned = shallowRef(false);
watch(
  () => sidebar.isMobile,
  (mobile) => {
    if (mobile || !gone.value) return;
    gone.value = false;
    returned.value = true;
  },
);

const onDissolved = (): void => {
  gone.value = true;
};
const column = useBehavior(sidebarBehavior, () => ({
  open: sidebar.open,
  side: props.side,
  peeking: sidebar.isPeeking,
  mobile: sidebar.isMobile,
  appear: returned.value,
  width: sidebar.width,
  onOpenChange: sidebar.setOpen,
  onResize: sidebar.resize,
  onDraggingChange: sidebar.setDragging,
  onDissolved,
}));
</script>

<template>
  <div
    v-if="props.collapsible === 'none'"
    v-bind="
      mergeProps(
        { ...sidebarAttrs({ side: props.side, variant: props.variant, collapsible: props.collapsible, bordered: props.bordered }) },
        $attrs,
      )
    "
  >
    <div data-part="clip">
      <SidebarPanel :raised="props.variant === 'floating'"><slot /></SidebarPanel>
    </div>
  </div>
  <SidebarDrawer v-else-if="sidebar.isMobile && gone" v-bind="$attrs" :side="props.side">
    <slot />
  </SidebarDrawer>
  <div
    v-else
    v-bind="
      mergeProps(
        {
          ...sidebarAttrs({
            side: props.side,
            variant: props.variant,
            collapsible: props.collapsible,
            bordered: props.bordered,
            open: sidebar.open,
          }),
        },
        $attrs,
      )
    "
    :ref="column.ref"
  >
    <div data-part="clip">
      <SidebarPanel :raised="props.variant === 'floating' || sidebar.isPeeking"><slot /></SidebarPanel>
      <SidebarRail v-if="props.rail" :tooltip-open="props.railTooltipOpen" />
    </div>
    <button v-if="sidebar.peek !== 'none'" v-bind="sidebarPeekEdgeAttrs({ peeking: sidebar.isPeeking })"></button>
  </div>
</template>
