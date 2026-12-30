<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/switch.css";
import { switchAttrs, switchBehavior, switchTrackAttrs } from "@zerx-ui/core/switch";
import { useId } from "vue";
import { useBehavior, useControllable } from "./adapter.ts";
import { switchProps } from "./switch.props.ts";

const props = defineProps(switchProps);
const emit = defineEmits<{ "update:checked": [checked: boolean]; checkedChange: [checked: boolean] }>();

const checked = useControllable<boolean>(
  () => props.checked,
  props.defaultChecked,
  (next) => {
    emit("update:checked", next);
    emit("checkedChange", next);
  },
);
const labelId = useId();
const toggle = useBehavior(switchBehavior, () => ({
  checked: checked.value,
  disabled: props.disabled,
  onCheckedChange: (next: boolean) => (checked.value = next),
}));
</script>

<template>
  <div v-bind="switchAttrs({ checked, disabled: props.disabled, size: props.size })" :ref="toggle.ref">
    <button v-bind="switchTrackAttrs({ checked, disabled: props.disabled, labelId })" type="button">
      <span data-part="thumb" aria-hidden="true"></span>
    </button>
    <span :id="labelId" data-part="label">{{ props.label }}</span>
  </div>
</template>
