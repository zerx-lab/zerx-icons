<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/checkbox.css";
import { checkboxAttrs, checkboxBehavior, checkboxInputAttrs, type CheckboxBehaviorOptions } from "@zerx-ui/core/checkbox";
import { mergeProps, watch } from "vue";
import { useBehavior, useControllable } from "./adapter.ts";
import CheckboxMark from "./CheckboxMark.vue";
import { checkboxProps } from "./checkbox.props.ts";

// 带隐藏 input 时有两个根节点:透传的属性交给按钮。
defineOptions({ inheritAttrs: false });
const props = defineProps(checkboxProps);
const emit = defineEmits<{ "update:checked": [checked: boolean]; checkedChange: [checked: boolean] }>();

function report(next: boolean): void {
  emit("update:checked", next);
  emit("checkedChange", next);
}

const checked = useControllable<boolean>(() => props.checked, props.defaultChecked, report);
const options = (): CheckboxBehaviorOptions => ({
  checked: checked.value,
  indeterminate: props.indeterminate,
  disabled: props.disabled,
  onCheckedChange: (next) => {
    // 半选时点击要报告 true,即使内部值本来就是 true。
    if (next === checked.value) report(next);
    else checked.value = next;
  },
});
const box = useBehavior(checkboxBehavior, options);
// 隐藏 input 后来才出现时,让行为重新同步它。
watch(
  () => [props.name, props.required],
  () => box.handle()?.update(options()),
  { flush: "post" },
);
</script>

<template>
  <button
    v-bind="mergeProps(checkboxAttrs({ checked, indeterminate: props.indeterminate, disabled: props.disabled, invalid: props.invalid, size: props.size, id: props.id, ariaLabel: props.ariaLabel }), $attrs)"
    :ref="box.ref"
    type="button"
  >
    <CheckboxMark />
  </button>
  <input
    v-if="props.name !== undefined || props.required"
    v-bind="checkboxInputAttrs()"
    type="checkbox"
    :name="props.name"
    :value="props.value"
    :required="props.required"
    :disabled="props.disabled"
  />
</template>
