<script setup lang="ts">
import { comboboxListAttrs } from "@zerx-ui/core/combobox";
import { useAutocomplete, type AutocompleteItemData } from "./autocomplete.props.ts";
import AutocompleteItem from "./AutocompleteItem.vue";
import { useHeldWhileClosed } from "./menu-root.ts";

defineSlots<{
  /** 自定义行;不传时每行显示数据里的图标和标签。 */
  item?(props: { item: AutocompleteItemData }): unknown;
}>();

const autocomplete = useAutocomplete();
const rows = useHeldWhileClosed(() => autocomplete.rows().rows, autocomplete.shown);
</script>

<template>
  <div v-bind="comboboxListAttrs(autocomplete.root.id)">
    <template v-for="item in rows()" :key="item.value">
      <slot name="item" :item="item">
        <AutocompleteItem :value="item.value" :disabled="item.disabled ?? false">
          <template v-if="item.icon" #icon><component :is="item.icon" /></template>
        </AutocompleteItem>
      </slot>
    </template>
  </div>
</template>
