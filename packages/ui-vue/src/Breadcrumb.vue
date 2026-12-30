<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/breadcrumb.css";
import { breadcrumbAttrs, breadcrumbBehavior, type BreadcrumbSeparatorKind } from "@zerx-ui/core/breadcrumb";
import { provide } from "vue";
import { useBehavior } from "./adapter.ts";
import { breadcrumbProps, breadcrumbSeparatorKey } from "./breadcrumb.props.ts";

const props = defineProps(breadcrumbProps);
const slots = defineSlots<{ default?(): unknown; separator?(): unknown }>();

const behavior = useBehavior(breadcrumbBehavior, () => undefined);
provide(breadcrumbSeparatorKey, () => (slots.separator ? (slots.separator() as never) : props.separator));

function kind(): BreadcrumbSeparatorKind {
  if (slots.separator) return "custom";
  return props.separator === undefined ? "chevron" : props.separator === null ? "none" : "custom";
}
</script>

<template>
  <nav v-bind="breadcrumbAttrs({ label: props.label, size: props.size, separator: kind() })" :ref="behavior.ref">
    <div data-part="highlight" aria-hidden="true"></div>
    <slot />
  </nav>
</template>
