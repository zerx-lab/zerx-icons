<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/sidebar.css";
import {
  sidebarPart,
  sidebarProviderBehavior,
  sidebarProviderVars,
  sidebarShortcut,
  writeSidebarCookie,
  type SidebarSide,
} from "@zerx-ui/core/sidebar";
import { computed, provide, reactive, shallowRef, toRef } from "vue";
import { useBehavior, useControllable } from "./adapter.ts";
import { sidebarKey, sidebarProviderProps } from "./sidebar.props.ts";

const props = defineProps(sidebarProviderProps);
const emit = defineEmits<{ "update:open": [open: boolean]; openChange: [open: boolean] }>();
defineSlots<{ default?(): unknown }>();

const open = useControllable<boolean>(
  () => props.open,
  props.defaultOpen,
  (next) => {
    if (props.persist) writeSidebarCookie(next);
    emit("update:open", next);
    emit("openChange", next);
  },
);
const openMobile = shallowRef(false);
const isMobile = shallowRef(false);
const peeking = shallowRef(false);
const dragging = shallowRef(false);
const side = shallowRef<SidebarSide>("left");
// 拖出来的宽度盖过 `width`,直到 `width` 变了。
const dragged = shallowRef<{ base: string; width: string } | null>(null);
const width = computed(() => (dragged.value?.base === props.width ? dragged.value.width : props.width));
const isPeeking = computed(() => peeking.value && !open.value && !isMobile.value && props.peek !== "none");
const shortcut = computed(() => sidebarShortcut(side.value, props.shortcut));

function toggleSidebar(): void {
  if (isMobile.value) openMobile.value = !openMobile.value;
  else open.value = !open.value;
}
const onPeekingChange = (next: boolean): void => {
  peeking.value = next;
};
const onMobileChange = (next: boolean): void => {
  isMobile.value = next;
};

const provider = useBehavior(sidebarProviderBehavior, () => ({
  open: open.value,
  shortcut: shortcut.value,
  peek: props.peek,
  peeking: isPeeking.value,
  dragging: dragging.value,
  breakpoint: props.mobileBreakpoint,
  onToggle: toggleSidebar,
  onPeekingChange,
  onMobileChange,
}));

provide(
  sidebarKey,
  reactive({
    state: toRef(() => (open.value ? ("expanded" as const) : ("collapsed" as const))),
    open: toRef(() => open.value),
    setOpen: (next: boolean | ((previous: boolean) => boolean)) => {
      open.value = typeof next === "function" ? next(open.value) : next;
    },
    openMobile: toRef(() => openMobile.value),
    setOpenMobile: (next: boolean | ((previous: boolean) => boolean)) => {
      openMobile.value = typeof next === "function" ? next(openMobile.value) : next;
    },
    isMobile: toRef(() => isMobile.value),
    toggleSidebar,
    isPeeking: toRef(() => isPeeking.value),
    width: toRef(() => width.value),
    side: toRef(() => side.value),
    shortcut: toRef(() => shortcut.value),
    peek: toRef(() => props.peek),
    widthMobile: toRef(() => props.widthMobile),
    dragging: toRef(() => dragging.value),
    setDragging: (next: boolean) => {
      dragging.value = next;
    },
    resize: (next: number) => {
      dragged.value = { base: props.width, width: `${next}px` };
    },
    setSide: (next: SidebarSide) => {
      side.value = next;
    },
    root: () => provider.element(),
  }),
);
</script>

<template>
  <div v-bind="sidebarPart('provider')" :style="sidebarProviderVars(width, props.widthMobile)" :ref="provider.ref">
    <slot />
  </div>
</template>
