<script setup lang="ts">
import { comboboxListAttrs } from "@zerx-ui/core/combobox";
import { useCombobox, useComboboxRows, type ComboboxItemData } from "./combobox.props.ts";
import ComboboxCreate from "./ComboboxCreate.vue";
import ComboboxItem from "./ComboboxItem.vue";

defineSlots<{
  /** 自定义行;不传时每行显示数据里的图标和标签。 */
  item?(props: { item: ComboboxItemData }): unknown;
}>();

const combobox = useCombobox();
const rows = useComboboxRows();
</script>

<template>
  <div v-bind="comboboxListAttrs(combobox.root.id, combobox.multiple())">
    <template v-for="item in rows().rows" :key="item.value">
      <slot name="item" :item="item">
        <ComboboxItem :value="item.value" :disabled="item.disabled ?? false">
          <template v-if="item.icon" #icon><component :is="item.icon" /></template>
        </ComboboxItem>
      </slot>
    </template>
    <ComboboxCreate v-if="rows().create !== null" :query="rows().create!" />
  </div>
</template>
