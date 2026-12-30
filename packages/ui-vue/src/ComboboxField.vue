<script setup lang="ts">
/** `ComboboxInput`(单选)与 `ComboboxChips`(多选)共用的字段。 */
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/combobox.css";
import {
  comboboxChipAttrs,
  comboboxChipRemoveAttrs,
  comboboxChipsBehavior,
  comboboxClearAttrs,
  comboboxControlAttrs,
  comboboxErrorAttrs,
  comboboxFieldAttrs,
  comboboxFieldBehavior,
  comboboxInputAttrs,
  comboboxPlaceholder,
  comboboxText,
  comboboxToggleAttrs,
} from "@zerx-ui/core/combobox";
import { chevronDown, close } from "@zerx-ui/core/glyphs";
import { menuFormBehavior, menuNativeAttrs } from "@zerx-ui/core/menu";
import { computed, useAttrs, type StyleValue } from "vue";
import { useBehavior } from "./adapter.ts";
import { comboboxFieldProps, labelOf, useCombobox } from "./combobox.props.ts";
import Icon from "./Icon.vue";
import Input from "./Input.vue";

defineOptions({ inheritAttrs: false });
const props = defineProps({ ...comboboxFieldProps, chips: Boolean });
defineSlots<{ icon?(): unknown }>();
const attrs = useAttrs();

const combobox = useCombobox();
const { controller, root } = combobox;
const off = () => root.disabled() || props.disabled;
const text = computed(() =>
  comboboxText(combobox.items(), combobox.selected(), combobox.multiple(), combobox.draft()),
);

function reset(): void {
  combobox.setDraft(null);
  combobox.setQuery("");
}
function clearSelection(): void {
  if (combobox.selected().length) combobox.setSelected([]);
}

const field = useBehavior(comboboxFieldBehavior, () => ({
  controller,
  open: root.open(),
  disabled: off(),
  multiple: combobox.multiple(),
  selected: combobox.selected().length > 0,
  onOpenChange: root.setOpen,
  onInput: (next: string, composing: boolean) => {
    combobox.setDraft(next);
    if (!composing) combobox.setQuery(next);
  },
  onClose: reset,
  onClear: () => {
    clearSelection();
    reset();
  },
  onClearSelection: clearSelection,
  onRemove: (value: string) => combobox.setSelected(combobox.selected().filter((other) => other !== value)),
}));
const chipList = useBehavior(comboboxChipsBehavior, () => undefined);

function input() {
  const { class: _class, style: _style, id, ...rest } = attrs;
  const picked = combobox.selected().length > 0;
  return {
    ...rest,
    ...comboboxInputAttrs({
      id: root.id,
      open: root.open(),
      invalid: Boolean(props.error),
      inputId: id as string | undefined,
    }),
    // 多选时输入框按已输入的字数占宽,放不下才换行。
    ...(props.chips && { style: { inlineSize: `${text.value.length + 1}ch` } }),
    value: text.value,
    disabled: off(),
    placeholder: props.chips && picked ? undefined : (props.placeholder ?? comboboxPlaceholder),
    autocomplete: "off",
    // 先于 `control` 上的行为收到:两个监听之间就可能刷新 DOM,那时框里的值要已经是新的。
    "onUpdate:value": combobox.setDraft,
  };
}

/** 参与原生表单与校验的隐藏控件。 */
const form = useBehavior(menuFormBehavior, () => ({
  focusTarget: () => controller.input,
  onReset: () => {
    combobox.setSelected(combobox.initial);
    reset();
  },
}));
function native() {
  const multiple = combobox.multiple();
  return {
    ...menuNativeAttrs(),
    name: combobox.name(),
    required: combobox.required(),
    multiple,
    disabled: off(),
    // 多选的值由各 option 的 `selected` 表达。
    ...(!multiple && { value: combobox.selected()[0] ?? "" }),
  };
}
function onNativeChange(event: Event): void {
  const options = (event.target as HTMLSelectElement).selectedOptions;
  combobox.setSelected(Array.from(options, (option) => option.value).filter(Boolean));
}
</script>

<template>
  <div
    v-bind="comboboxFieldAttrs({
      variant: props.variant,
      size: props.size ?? root.size(),
      open: root.open(),
      disabled: off(),
      invalid: Boolean(props.error),
      multiple: props.chips,
      icon: Boolean($slots.icon),
      chips: props.chips && combobox.selected().length > 0,
    })"
    :class="attrs.class"
    :style="attrs.style as StyleValue"
  >
    <div v-bind="comboboxControlAttrs()" :ref="field.ref">
      <span v-if="$slots.icon" data-part="icon" aria-hidden="true"><slot name="icon" /></span>
      <div v-if="props.chips" data-part="chips" :ref="chipList.ref">
        <span
          v-for="value in combobox.selected()"
          :key="value"
          v-bind="comboboxChipAttrs(value, labelOf(combobox.items(), value), combobox.items().find((item) => item.value === value)?.color)"
        >
          <span data-part="chip-label">{{ labelOf(combobox.items(), value) }}</span>
          <button v-bind="comboboxChipRemoveAttrs(labelOf(combobox.items(), value))" :disabled="off()">
            <Icon :glyph="close" />
          </button>
        </span>
        <Input v-bind="input()" />
      </div>
      <Input v-else v-bind="input()" />
      <button
        v-if="props.clearable"
        v-bind="comboboxClearAttrs(combobox.selected().length > 0 || text !== '')"
        :disabled="off()"
      >
        <Icon :glyph="close" />
      </button>
      <button v-bind="comboboxToggleAttrs()" :disabled="off()">
        <Icon :glyph="chevronDown" :stroke-width="2" />
      </button>
    </div>
    <select
      v-if="combobox.name() !== undefined || combobox.required()"
      v-bind="native()"
      :ref="form.ref"
      @change="onNativeChange"
    >
      <option v-if="!combobox.multiple()" value=""></option>
      <option
        v-for="value in combobox.selected()"
        :key="value"
        :value="value"
        v-bind="combobox.multiple() ? { selected: true } : {}"
      ></option>
    </select>
    <span v-if="props.error" v-bind="comboboxErrorAttrs(root.id)">{{ props.error }}</span>
  </div>
</template>
