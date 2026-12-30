<script setup lang="ts">
/** 窄屏抽屉:portal,退场结束后卸载。 */
import {
  sidebarDrawerAttrs,
  sidebarDrawerBehavior,
  sidebarPart,
  sidebarProviderVars,
  sidebarSurface,
  type SidebarSide,
} from "@zerx-ui/core/sidebar";
import { inject, mergeProps, provide, type PropType } from "vue";
import { Portal, surfaceKey, useBehavior, useHeld } from "./adapter.ts";
import { useSidebarInternal } from "./sidebar.props.ts";

defineOptions({ inheritAttrs: false });
const props = defineProps({ side: { type: String as PropType<SidebarSide>, required: true } });
defineSlots<{ default?(): unknown }>();

const sidebar = useSidebarInternal();
const substrate = inject(surfaceKey, () => 1);
provide(surfaceKey, () => sidebarSurface(substrate(), true));

const { mounted, release } = useHeld(() => sidebar.openMobile);
const source = (): Element | null => sidebar.root();
const drawer = useBehavior(sidebarDrawerBehavior, () => ({
  open: sidebar.openMobile,
  side: props.side,
  source,
  onOpenChange: sidebar.setOpenMobile,
  onExitComplete: release,
}));
</script>

<template>
  <Portal v-if="mounted">
    <div v-bind="sidebarPart('scrim')" aria-hidden="true"></div>
    <div
      v-bind="
        mergeProps(
          { ...sidebarDrawerAttrs({ side: props.side, substrate: substrate() }) },
          { style: sidebarProviderVars(sidebar.width, sidebar.widthMobile) },
          $attrs,
        )
      "
      :ref="drawer.ref"
    >
      <slot />
    </div>
  </Portal>
</template>
