<script setup lang="ts">
import "@zerx-ui/core/styles/field.css";
import {
  fieldErrorAttrs,
  fieldErrorIconAttrs,
  fieldErrorListAttrs,
  fieldErrorMessages,
  fieldErrorTextAttrs,
} from "@zerx-ui/core/field";
import { circleAlert } from "@zerx-ui/core/glyphs";
import { computed, useId, type VNode } from "vue";
import { hasContent } from "./adapter.ts";
import { fieldErrorProps } from "./field.props.ts";
import Icon from "./Icon.vue";

const props = defineProps(fieldErrorProps);
const slots = defineSlots<{ default?(): VNode[] }>();

const generated = useId();
const messages = computed(() => fieldErrorMessages(props.errors));
/** 插槽有内容时优先于 `errors`。 */
const custom = (): boolean => hasContent(slots.default?.());
</script>

<template>
  <div v-if="custom() || messages.length" v-bind="fieldErrorAttrs({ id: props.id ?? generated })">
    <Icon :glyph="circleAlert" :stroke-width="2" v-bind="fieldErrorIconAttrs()" />
    <div v-bind="fieldErrorTextAttrs()">
      <slot v-if="custom()" />
      <template v-else-if="messages.length === 1">{{ messages[0] }}</template>
      <ul v-else v-bind="fieldErrorListAttrs()">
        <li v-for="message in messages" :key="message">{{ message }}</li>
      </ul>
    </div>
  </div>
</template>
