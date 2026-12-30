<script setup lang="ts">
/**
 * 菜单弹层(根菜单与子菜单):挂载到退场播完、portal、遮挡层与面板结构,并向行提供上下文。
 * 透传的属性写在面板(`popup`)上。
 */
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/menu.css";
import type { Attrs } from "@zerx-ui/core/attrs";
import type { BehaviorFactory } from "@zerx-ui/core/behavior";
import {
  menuPopupAttrs,
  menuPopupBehavior,
  menuPositionerAttrs,
  menuShieldAttrs,
  menuSurface,
  type Menu,
  type MenuPopupAttrsOptions,
  type MenuPopupOptions,
  type MenuSize,
} from "@zerx-ui/core/menu";
import { inject, mergeProps, provide, type PropType } from "vue";
import { Portal, surfaceKey, useBehavior, useHeld } from "./adapter.ts";
import { menuPanelKey } from "./menu.props.ts";

defineOptions({ inheritAttrs: false });
const props = defineProps({
  /** 面板与锚点的 id 由它派生。 */
  id: { type: String, required: true },
  menu: { type: Object as PropType<Menu>, required: true },
  open: { type: Boolean, required: true },
  setOpen: { type: Function as PropType<(open: boolean) => void>, required: true },
  sub: Boolean,
  multiple: Boolean,
  size: String as PropType<MenuSize>,
  /** 定位、焦点等其余的行为选项。 */
  options: Object as PropType<Partial<MenuPopupOptions>>,
  /** 面板属性;select、combobox 等换掉角色与类名。 */
  popupAttrs: {
    type: Function as PropType<(options: MenuPopupAttrsOptions) => Attrs>,
    default: menuPopupAttrs,
  },
  /** 弹层行为,只在 `setup` 时取一次。 */
  behavior: Function as PropType<BehaviorFactory<HTMLElement, MenuPopupOptions>>,
  /** 渲染在行间移动的焦点环。 */
  focusRing: Boolean,
});
defineSlots<{ default?(): unknown }>();

const substrate = inject(surfaceKey, () => 1);
provide(surfaceKey, () => menuSurface(substrate()));
provide(menuPanelKey, {
  menu: props.menu,
  multiple: () => props.multiple,
  size: () => props.size,
  open: () => props.open,
});

const { mounted, release } = useHeld(() => props.open);
const popup = useBehavior(props.behavior ?? menuPopupBehavior, () => ({
  ...props.options,
  menu: props.menu,
  open: props.open,
  multiple: props.multiple,
  onOpenChange: props.setOpen,
  onExitComplete: release,
}));
</script>

<template>
  <Portal v-if="mounted">
    <!-- 遮挡层必须紧挨在定位层前面。 -->
    <div v-if="!props.sub" v-bind="menuShieldAttrs()"></div>
    <div v-bind="menuPositionerAttrs({ sub: props.sub })" :ref="popup.ref">
      <div v-bind="mergeProps({ ...props.popupAttrs({ id: props.id, sub: props.sub, size: props.size, substrate: substrate() }) }, $attrs)">
        <div data-part="viewport">
          <div data-part="list">
            <div v-if="props.multiple" data-part="merge-layer" aria-hidden="true"></div>
            <div v-else data-part="indicator" aria-hidden="true"></div>
            <div data-part="highlight" aria-hidden="true"></div>
            <div v-if="props.focusRing" data-part="focus-ring" aria-hidden="true"></div>
            <slot />
          </div>
        </div>
        <div data-part="scrollbar" aria-hidden="true"><div data-part="thumb"></div></div>
      </div>
    </div>
  </Portal>
</template>
