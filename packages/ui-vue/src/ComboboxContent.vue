<script setup lang="ts">
import "@zerx-ui/core/styles/combobox.css";
import { comboboxContentAttrs, comboboxContentBehavior, comboboxRows } from "@zerx-ui/core/combobox";
import { provide } from "vue";
import { comboboxContentProps, comboboxRowsKey, useCombobox } from "./combobox.props.ts";
import { useHeldWhileClosed } from "./menu-root.ts";
import MenuPopup from "./MenuPopup.vue";

defineOptions({ inheritAttrs: false });
const props = defineProps(comboboxContentProps);
defineSlots<{ default?(): unknown }>();

const combobox = useCombobox();
const { controller, root } = combobox;
const behavior = comboboxContentBehavior(controller);

provide(
  comboboxRowsKey,
  useHeldWhileClosed(
    () =>
      comboboxRows({
        items: combobox.items(),
        selected: combobox.selected(),
        multiple: combobox.multiple(),
        query: combobox.query(),
        filter: combobox.filter(),
        hideSelected: combobox.hideSelected(),
        creatable: combobox.onCreate() !== undefined,
      }),
    root.open,
  ),
);
</script>

<template>
  <MenuPopup
    v-bind="$attrs"
    :id="root.id"
    :menu="controller.menu"
    :open="root.open()"
    :set-open="root.setOpen"
    :multiple="combobox.multiple()"
    :size="root.size()"
    :popup-attrs="comboboxContentAttrs"
    :behavior="behavior"
    :options="props"
  >
    <slot />
  </MenuPopup>
</template>
