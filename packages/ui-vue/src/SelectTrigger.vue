<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/select.css";
import { chevronDown } from "@zerx-ui/core/glyphs";
import { menuFormBehavior, menuNativeAttrs } from "@zerx-ui/core/menu";
import {
  selectErrorAttrs,
  selectFieldAttrs,
  selectPlaceholder,
  selectTriggerAttrs,
  selectTriggerBehavior,
} from "@zerx-ui/core/select";
import { computed, useAttrs, type StyleValue } from "vue";
import { useBehavior } from "./adapter.ts";
import Icon from "./Icon.vue";
import { SlotOutlet } from "./menu-root.ts";
import { selectTriggerProps, useSelect } from "./select.props.ts";

defineOptions({ inheritAttrs: false });
const props = defineProps(selectTriggerProps);
defineSlots<{ icon?(): unknown }>();
const attrs = useAttrs();

const select = useSelect();
const { root } = select;
const off = () => root.disabled() || props.disabled;
const items = computed(select.items);
const picked = computed(() => items.value.find((item) => item.value === select.value()));

const trigger = useBehavior(selectTriggerBehavior, () => ({
  menu: root.menu,
  open: root.open(),
  disabled: off(),
  value: select.value(),
  items: items.value,
  onOpenChange: root.setOpen,
  onValueChange: select.setValue,
}));
const form = useBehavior(menuFormBehavior, () => ({
  focusTarget: () => root.menu.anchor as HTMLElement | null,
  onReset: () => select.setValue(select.initial),
}));

function button() {
  const { class: _class, style: _style, id, ...rest } = attrs;
  const own = selectTriggerAttrs({
    id: root.id,
    open: root.open(),
    disabled: off(),
    required: select.required(),
    variant: props.variant,
    invalid: Boolean(props.error),
    empty: !picked.value,
    triggerId: id as string | undefined,
  });
  // 值为 `undefined` 的不写,不盖掉调用方传的同名属性。
  for (const [key, value] of Object.entries(own)) if (value !== undefined) rest[key] = value;
  return rest;
}
</script>

<template>
  <div v-bind="selectFieldAttrs({ size: root.size() })" :class="attrs.class" :style="attrs.style as StyleValue">
    <button v-bind="button()" :ref="trigger.ref">
      <span v-if="picked?.icon || $slots.icon" data-part="icon" aria-hidden="true">
        <SlotOutlet v-if="picked?.icon" :render="picked.icon" />
        <slot v-else name="icon" />
      </span>
      <span data-part="value">{{ picked?.label ?? props.placeholder ?? selectPlaceholder }}</span>
      <span data-part="chevron" aria-hidden="true"><Icon :glyph="chevronDown" :stroke-width="2" /></span>
    </button>
    <!-- 参与原生表单与校验的隐藏控件。 -->
    <select
      v-if="select.name() !== undefined || select.required()"
      v-bind="menuNativeAttrs()"
      :ref="form.ref"
      :name="select.name()"
      :required="select.required()"
      :disabled="off()"
      :value="select.value()"
      @change="select.setValue(($event.target as HTMLSelectElement).value)"
    >
      <option value=""></option>
      <option v-if="select.value()" :value="select.value()"></option>
    </select>
    <span v-if="props.error" v-bind="selectErrorAttrs(root.id)">{{ props.error }}</span>
  </div>
</template>
