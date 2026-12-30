<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/autocomplete.css";
import {
  autocompleteClearAttrs,
  autocompleteControlAttrs,
  autocompleteFieldAttrs,
  autocompleteFieldBehavior,
  autocompleteGhostAttrs,
  autocompleteInputAttrs,
} from "@zerx-ui/core/autocomplete";
import { comboboxPlaceholder } from "@zerx-ui/core/combobox";
import { arrowDown, close, spinner } from "@zerx-ui/core/glyphs";
import { useAttrs, type StyleValue } from "vue";
import { useBehavior } from "./adapter.ts";
import { autocompleteInputProps, useAutocomplete } from "./autocomplete.props.ts";
import Icon from "./Icon.vue";
import Input from "./Input.vue";
import Kbd from "./Kbd.vue";

defineOptions({ inheritAttrs: false });
const props = defineProps(autocompleteInputProps);
defineSlots<{ icon?(): unknown }>();
const attrs = useAttrs();

const autocomplete = useAutocomplete();
const { controller, root } = autocomplete;
const off = () => root.disabled() || props.disabled;

const field = useBehavior(autocompleteFieldBehavior, () => {
  // 补全串不变、框里文字变了时,行为也要重新量一次补全放不放得下。
  void autocomplete.text();
  return {
    controller,
    open: root.open(),
    shown: autocomplete.shown(),
    disabled: off(),
    loading: autocomplete.loading(),
    completion: autocomplete.completion(),
    onOpenChange: root.setOpen,
    onInput: (next: string, composing: boolean) => {
      autocomplete.setDraft(composing ? next : null);
      if (!composing) autocomplete.setValue(next);
    },
    onPick: (label: string) => {
      autocomplete.setDraft(null);
      autocomplete.setValue(label);
      root.setOpen(false);
    },
    onClear: () => {
      autocomplete.setDraft(null);
      autocomplete.setValue("");
    },
  };
});

function input() {
  const { class: _class, style: _style, id, ...rest } = attrs;
  return {
    ...rest,
    ...autocompleteInputAttrs({
      id: root.id,
      open: autocomplete.shown(),
      invalid: props.error,
      loading: autocomplete.loading(),
      inputId: id as string | undefined,
    }),
    value: autocomplete.text(),
    disabled: off(),
    placeholder: props.placeholder ?? comboboxPlaceholder,
    autocomplete: "off",
    // 先于 `control` 上的行为收到:两个监听之间就可能刷新 DOM,那时框里的值要已经是新的。
    "onUpdate:value": autocomplete.setDraft,
  };
}
</script>

<template>
  <div
    v-bind="autocompleteFieldAttrs({
      size: root.size(),
      open: autocomplete.shown(),
      disabled: off(),
      invalid: props.error,
      loading: autocomplete.loading(),
    })"
    :class="attrs.class"
    :style="attrs.style as StyleValue"
  >
    <div v-bind="autocompleteControlAttrs()" :ref="field.ref">
      <span v-if="$slots.icon" data-part="leading">
        <span data-part="icon" aria-hidden="true"><slot name="icon" /></span>
        <span data-part="spinner" aria-hidden="true"><Icon :glyph="spinner" /></span>
      </span>
      <span data-part="area">
        <Input v-bind="input()" />
        <span v-if="autocomplete.completion() !== null" v-bind="autocompleteGhostAttrs()">
          <span data-part="ghost-typed">{{ autocomplete.text() }}</span>
          <span data-part="ghost-rest">{{ autocomplete.completion()!.slice(autocomplete.text().length) }}</span>
          <Kbd>Tab</Kbd>
        </span>
      </span>
      <span data-part="hint" aria-hidden="true"><Icon :glyph="arrowDown" /></span>
      <span v-if="!$slots.icon" data-part="spinner" aria-hidden="true"><Icon :glyph="spinner" /></span>
      <button v-if="props.clearable" v-bind="autocompleteClearAttrs(autocomplete.text() !== '')" :disabled="off()">
        <Icon :glyph="close" />
      </button>
    </div>
  </div>
</template>
