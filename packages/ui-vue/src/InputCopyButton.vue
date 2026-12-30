<script setup lang="ts">
/** InputCopy 的整行按钮;单独成组件,icon 变体才能再套一层 Tooltip。 */
import { copy } from "@zerx-ui/core/glyphs";
import {
  inputCopyActionAttrs,
  inputCopyItemAttrs,
  inputCopyMarkAttrs,
  inputCopyMarks,
  inputCopySizerAttrs,
  inputCopyStatuses,
  inputCopySwapAttrs,
  inputCopyText,
  inputCopyTextAttrs,
  inputCopyValueAttrs,
  type InputCopyStatus,
} from "@zerx-ui/core/input-copy";
import Icon from "./Icon.vue";
import { inputCopyProps } from "./input-copy.props.ts";

const props = defineProps({
  value: inputCopyProps.value,
  variant: inputCopyProps.variant,
  align: inputCopyProps.align,
});

/** `align="left"` 时操作在前。 */
const order = () => (props.align === "left" ? (["action", "value"] as const) : (["value", "action"] as const));
const markOf = (status: InputCopyStatus) => (status === "idle" ? null : inputCopyMarks[status]);
</script>

<template>
  <button>
    <template v-for="part in order()" :key="part">
      <span v-if="part === 'value'" v-bind="inputCopyValueAttrs()">
        <mark v-bind="inputCopyMarkAttrs()">{{ props.value }}</mark>
      </span>
      <span v-else v-bind="inputCopyActionAttrs()">
        <span v-bind="inputCopySwapAttrs()">
          <span v-for="status in inputCopyStatuses" :key="status" v-bind="inputCopyItemAttrs(status)">
            <svg
              v-if="markOf(status)"
              :viewBox="markOf(status)?.viewBox"
              fill="none"
              stroke="currentColor"
              :stroke-width="props.variant === 'button' ? 2 : 1.5"
              stroke-linecap="round"
              stroke-linejoin="round"
              aria-hidden="true"
            >
              <path :d="markOf(status)?.path" pathLength="1" />
            </svg>
            <Icon v-else :glyph="copy" />
            <span v-if="props.variant === 'button'" v-bind="inputCopyTextAttrs()">
              <span v-bind="inputCopySizerAttrs()">{{ inputCopyText.copied }}</span>
              <span>{{ inputCopyText[status] }}</span>
            </span>
          </span>
        </span>
      </span>
    </template>
  </button>
</template>
