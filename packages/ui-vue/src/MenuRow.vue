<script setup lang="ts">
/** 菜单行的标记。属性、事件和行为由使用它的部件加在根元素上。 */
import { chevronRight } from "@zerx-ui/core/glyphs";
import type { PropType } from "vue";
import Icon from "./Icon.vue";
import KbdGroup from "./KbdGroup.vue";
import MenuCheck from "./MenuCheck.vue";

const props = defineProps({
  label: { type: String, required: true },
  checked: { type: Boolean, default: undefined },
  shortcut: [String, Array] as PropType<string | readonly string[]>,
  /** 子菜单触发行的右箭头。 */
  chevron: Boolean,
});
defineSlots<{ leading?(): unknown; icon?(): unknown }>();
</script>

<template>
  <div>
    <span v-if="$slots.leading" data-part="leading"><slot name="leading" /></span>
    <span v-if="$slots.icon" data-part="icon" aria-hidden="true"><slot name="icon" /></span>
    <span data-part="text">
      <span aria-hidden="true">{{ props.label }}</span>
      <span>{{ props.label }}</span>
    </span>
    <MenuCheck v-if="props.checked !== undefined" />
    <KbdGroup v-if="props.shortcut?.length" :keys="props.shortcut" data-part="shortcut" aria-hidden="true" />
    <span v-if="props.chevron" data-part="chevron" aria-hidden="true"><Icon :glyph="chevronRight" /></span>
  </div>
</template>
