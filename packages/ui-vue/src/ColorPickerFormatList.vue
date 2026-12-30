<script setup lang="ts">
import "@zerx-ui/core/styles/dropdown.css";
import type { ColorFormat } from "@zerx-ui/core/color-picker";
import { shallowRef, watch, type PropType } from "vue";
import { useDropdown } from "./dropdown.props.ts";
import MenuItem from "./MenuItem.vue";
import MenuPopup from "./MenuPopup.vue";

const props = defineProps({
  format: { type: String as PropType<ColorFormat>, required: true },
  /** 随页面打开时不抢焦点,直到使用者自己进入菜单。 */
  stealth: Boolean,
});
const emit = defineEmits<{ select: [format: ColorFormat] }>();

const dropdown = useDropdown();
const stealth = shallowRef(props.stealth);
watch(
  () => dropdown.open(),
  (open) => {
    if (!open) stealth.value = false;
  },
  { immediate: true },
);
const formats: ColorFormat[] = ["hex", "rgb", "hsl", "oklch"];
</script>

<template>
  <MenuPopup
    :id="dropdown.id"
    class="zx-color-format-menu"
    :menu="dropdown.menu"
    :open="dropdown.open()"
    :set-open="dropdown.setOpen"
    :size="dropdown.size()"
    :options="{ focus: stealth ? 'none' : 'rows', shield: !stealth }"
    @pointerdown="stealth = false"
  >
    <MenuItem
      v-for="each in formats"
      :key="each"
      :value="each"
      :label="each.toUpperCase()"
      :checked="each === props.format"
      @select="emit('select', each)"
    />
  </MenuPopup>
</template>
