<script setup lang="ts">
import {
  numberFieldGroupAttrs,
  numberFieldGroupBehavior,
  numberFieldHighlightAttrs,
  numberFieldSteppersAttrs,
} from "@zerx-ui/core/number-field";
import { useBehavior } from "./adapter.ts";
import { useNumberField } from "./number-field.props.ts";
import NumberFieldDecrement from "./NumberFieldDecrement.vue";
import NumberFieldIncrement from "./NumberFieldIncrement.vue";
import NumberFieldInput from "./NumberFieldInput.vue";

defineSlots<{ default?(): unknown }>();
const context = useNumberField("NumberFieldGroup");
const NONE = {};
const group = useBehavior(numberFieldGroupBehavior, () => NONE);
</script>

<template>
  <div v-bind="numberFieldGroupAttrs()" :ref="group.ref">
    <div v-bind="numberFieldHighlightAttrs()"></div>
    <slot>
      <NumberFieldInput />
      <span v-if="context.options().steppers" v-bind="numberFieldSteppersAttrs()">
        <NumberFieldDecrement />
        <NumberFieldIncrement />
      </span>
    </slot>
  </div>
</template>
