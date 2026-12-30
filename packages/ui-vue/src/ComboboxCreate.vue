<script setup lang="ts">
/** 新建行。 */
import { plus } from "@zerx-ui/core/glyphs";
import { menuItemBehavior, menuOptionAttrs } from "@zerx-ui/core/menu";
import { useId } from "vue";
import { useBehavior } from "./adapter.ts";
import { useCombobox } from "./combobox.props.ts";
import Icon from "./Icon.vue";

/** 私有区字符开头,不与使用者的值冲突。 */
const CREATE = "\uE000create";

const props = defineProps({ query: { type: String, required: true } });

const combobox = useCombobox();
const itemId = useId();
const row = useBehavior(menuItemBehavior, () => ({
  onSelect: () => {
    const item = combobox.onCreate()?.(props.query);
    const selected = combobox.selected();
    if (item && !selected.includes(item.value)) {
      combobox.setSelected(combobox.multiple() ? [...selected, item.value] : [item.value]);
    }
    combobox.root.setOpen(false);
    combobox.setDraft(null);
    combobox.setQuery("");
  },
}));
</script>

<template>
  <div
    v-bind="menuOptionAttrs({ id: itemId, value: CREATE, label: combobox.createLabel(props.query), keepOpen: true })"
    :ref="row.ref"
  >
    <span data-part="icon" aria-hidden="true"><Icon :glyph="plus" /></span>
    <span data-part="text">{{ combobox.createLabel(props.query) }}</span>
  </div>
</template>
