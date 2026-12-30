<script setup lang="ts">
import type { SelectItemData } from "@zerx-ui/core/select";
import { onBeforeUpdate, provide, shallowRef, useSlots, type Slot, type Slots, type VNode } from "vue";
import { useControllable } from "./adapter.ts";
import { useMenuRootState } from "./menu-root.ts";
import { selectKey, selectProps } from "./select.props.ts";
import SelectItem from "./SelectItem.vue";

const props = defineProps(selectProps);
const emit = defineEmits<{
  "update:value": [value: string];
  valueChange: [value: string];
  "update:open": [open: boolean];
  openChange: [open: boolean];
}>();
defineSlots<{ default?(): unknown }>();

const root = useMenuRootState(props, (next) => {
  emit("update:open", next);
  emit("openChange", next);
});
const value = useControllable<string>(
  () => props.value,
  props.defaultValue,
  (next) => {
    emit("update:value", next);
    emit("valueChange", next);
  },
);

function collect(nodes: VNode[] | undefined, into: SelectItemData<Slot>[]): SelectItemData<Slot>[] {
  for (const node of nodes ?? []) {
    const children = node.children as VNode[] | Slots | string | null;
    if (node.type === SelectItem) {
      const item = node.props as { value: string; label: string; disabled?: boolean | "" };
      into.push({
        value: item.value,
        label: item.label,
        disabled: item.disabled === "" || item.disabled,
        icon: (children as Slots | null)?.icon,
      });
    } else if (Array.isArray(children)) collect(children, into);
    else if (children && typeof children === "object") collect(children.default?.({}), into);
  }
  return into;
}

const slots = useSlots();
// 只有插槽内容换了(本组件重新渲染)而响应式依赖没变时,也要重新收集。
const revision = shallowRef(0);
onBeforeUpdate(() => revision.value++);

provide(selectKey, {
  root,
  value: () => value.value,
  setValue: (next) => (value.value = next),
  initial: props.defaultValue,
  items: () => {
    void revision.value;
    return collect(slots.default?.(), []);
  },
  name: () => props.name,
  required: () => props.required,
});
</script>

<template>
  <slot />
</template>
