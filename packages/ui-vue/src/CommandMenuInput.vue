<script setup lang="ts">
import {
  commandMenuInputAttrs,
  commandMenuInputRowAttrs,
  commandMenuPlaceholder,
} from "@zerx-ui/core/command-menu";
import { search } from "@zerx-ui/core/glyphs";
import { mergeProps, useAttrs } from "vue";
import { vFieldValue } from "./adapter.ts";
import { commandMenuInputProps, useCommandMenu } from "./command-menu.props.ts";
import Icon from "./Icon.vue";

defineOptions({ inheritAttrs: false });
const props = defineProps(commandMenuInputProps);
defineSlots<{ icon?(): unknown }>();
const attrs = useAttrs();
const menu = useCommandMenu();

function input() {
  return mergeProps(
    { autocomplete: "off", autocorrect: "off", autocapitalize: "off", spellcheck: "false" },
    attrs,
    { ...commandMenuInputAttrs({ id: menu.id, autoFocus: menu.inDialog }) },
    {
      type: "text",
      placeholder: props.placeholder ?? commandMenuPlaceholder,
      // 先于菜单根上的行为收到:两个监听之间就可能刷新 DOM,那时框里的值要已经是新的。
      onInput: (event: Event) => menu.setDraft((event.target as HTMLInputElement).value),
    },
  );
}
</script>

<template>
  <div v-bind="commandMenuInputRowAttrs()">
    <span v-if="props.icon" data-part="icon" aria-hidden="true">
      <slot name="icon"><Icon :glyph="search" /></slot>
    </span>
    <!-- 文字由行为上报;不用 `:value`,它会打断输入法组字。 -->
    <input v-bind="input()" v-field-value="{ value: menu.text() }" />
  </div>
</template>
