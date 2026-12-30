<script setup lang="ts">
import { accordionPanelAttrs, accordionPanelBehavior } from "@zerx-ui/core/accordion";
import { mergeProps, useAttrs } from "vue";
import { useAccordionItem } from "./accordion.props.ts";
import { useBehavior } from "./adapter.ts";

// `class` 落在内容区,其余属性落在面板上。
defineOptions({ inheritAttrs: false });
defineSlots<{ default?(): unknown }>();

const attrs = useAttrs();
const item = useAccordionItem();
const panel = useBehavior(accordionPanelBehavior, () => ({ open: item.open() }));

function panelAttrs() {
  const { class: _, ...rest } = attrs;
  return mergeProps(rest, { ...accordionPanelAttrs({ ids: item.ids }) });
}
</script>

<template>
  <div v-bind="panelAttrs()" :ref="panel.ref">
    <div data-part="collapse-content">
      <!-- 没传 `class` 时不写这个属性。 -->
      <div data-part="body" v-bind="$attrs.class ? { class: $attrs.class } : {}">
        <slot />
      </div>
    </div>
  </div>
</template>
