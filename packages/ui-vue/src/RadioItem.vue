<script setup lang="ts">
import { radioInputAttrs, radioItemAttrs } from "@zerx-ui/core/radio-group";
import { computed, inject, mergeProps } from "vue";
import { radioGroupKey, radioItemProps } from "./radio-group.props.ts";

// 带隐藏 input 时有两个根节点:透传的属性交给行。
defineOptions({ inheritAttrs: false });
const props = defineProps(radioItemProps);
const group = inject(radioGroupKey, null);
const checked = computed(() => group?.value() === props.value);
const name = computed(() => group?.name());
</script>

<template>
  <div v-bind="mergeProps(radioItemAttrs({ value: props.value, label: props.label, checked, tabStop: checked }), $attrs)">
    <span data-part="circle" aria-hidden="true">
      <span data-part="dot"></span>
    </span>
    <span data-part="text">
      <span aria-hidden="true">{{ props.label }}</span>
      <span>{{ props.label }}</span>
    </span>
  </div>
  <input
    v-if="name !== undefined"
    v-bind="radioInputAttrs()"
    type="radio"
    :name="name"
    :value="props.value"
    :required="group?.required()"
  />
</template>
