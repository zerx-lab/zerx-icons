<script setup lang="ts">
/** DatePicker 与 ColorPickerPopover 共用的弹层标记;行为在 core 的 `popover.ts`。打开时挂进 portal,关闭后留到退场播完。 */
import "@zerx-ui/core/styles/popover.css";
import {
  popoverBehavior,
  popoverPanelAttrs,
  popoverPositionerAttrs,
  popoverShieldAttrs,
  type PopoverOptions,
  type PopoverPanelAttrsOptions,
} from "@zerx-ui/core/popover";
import { inject, provide, type PropType } from "vue";
import { Portal, surfaceKey, useBehavior, useHeld } from "./adapter.ts";

const props = defineProps({
  open: { type: Boolean, required: true },
  options: { type: Object as PropType<Omit<PopoverOptions, "open" | "onExitComplete">>, required: true },
  panel: { type: Object as PropType<Omit<PopoverPanelAttrsOptions, "substrate">>, required: true },
  /** 是否铺透明遮挡层。 */
  shield: Boolean,
  panelRef: Function as PropType<(element: unknown) => void>,
});
defineSlots<{ default?(): unknown }>();

const substrate = inject(surfaceKey, () => 1);
provide(surfaceKey, () => Math.min(substrate() + 2, 8));
const { mounted, release } = useHeld(() => props.open);
const layer = useBehavior(popoverBehavior, () => ({ ...props.options, open: props.open, onExitComplete: release }));
</script>

<template>
  <Portal v-if="mounted">
    <div v-if="props.shield" v-bind="popoverShieldAttrs()"></div>
    <div v-bind="popoverPositionerAttrs()" :ref="layer.ref">
      <div v-bind="popoverPanelAttrs({ ...props.panel, substrate: substrate() })" :ref="props.panelRef">
        <slot />
      </div>
    </div>
  </Portal>
</template>
