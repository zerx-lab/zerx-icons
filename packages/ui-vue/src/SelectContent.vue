<script setup lang="ts">
import "@zerx-ui/core/styles/select.css";
import { selectContentAttrs, selectContentBehavior } from "@zerx-ui/core/select";
import MenuPopup from "./MenuPopup.vue";
import { useSelect } from "./select.props.ts";

defineOptions({ inheritAttrs: false });
defineSlots<{ default?(): unknown }>();

const { root } = useSelect();
</script>

<template>
  <MenuPopup
    v-bind="$attrs"
    :id="root.id"
    :menu="root.menu"
    :open="root.open()"
    :set-open="root.setOpen"
    :size="root.size()"
    :popup-attrs="selectContentAttrs"
    :behavior="selectContentBehavior"
    focus-ring
  >
    <slot />
  </MenuPopup>
</template>
