<script setup lang="ts">
import { accordionTriggerAttrs } from "@zerx-ui/core/accordion";
import { chevronRight } from "@zerx-ui/core/glyphs";
import { inject, mergeProps } from "vue";
import { accordionKey, useAccordionItem } from "./accordion.props.ts";
import Icon from "./Icon.vue";

// 透传的属性落在按钮上,不落在外层的标题上。
defineOptions({ inheritAttrs: false });
defineSlots<{ default?(): unknown }>();

const root = inject(accordionKey, null);
const item = useAccordionItem();

function onClick(event: MouseEvent): void {
  if (!event.defaultPrevented && !item.disabled()) root?.toggle(item.value());
}
</script>

<template>
  <h3 data-part="header">
    <button
      v-bind="
        mergeProps($attrs, { ...accordionTriggerAttrs({ ids: item.ids, open: item.open(), disabled: item.disabled() }) }, { onClick })
      "
    >
      <span data-part="label">
        <span aria-hidden="true"><slot /></span>
        <span><slot /></span>
      </span>
      <span data-part="chevron" aria-hidden="true">
        <Icon :glyph="chevronRight" />
      </span>
    </button>
  </h3>
</template>
