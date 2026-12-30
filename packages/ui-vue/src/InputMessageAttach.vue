<script setup lang="ts">
import { plus } from "@zerx-ui/core/glyphs";
import Button from "./Button.vue";
import Icon from "./Icon.vue";
import { inputMessageAttachProps } from "./input-message.props.ts";
import Tooltip from "./Tooltip.vue";

// 透传的属性(disabled、class、事件)给按钮,不给 Tooltip。
defineOptions({ inheritAttrs: false });
const props = defineProps(inputMessageAttachProps);
defineSlots<{ default?(): unknown }>();
</script>

<template>
  <Tooltip :content="props.label">
    <Button v-bind="$attrs" variant="ghost" size="icon-compact" :label="props.label" data-part="attach" :data-accept="props.accept">
      <slot><Icon :glyph="plus" /></slot>
    </Button>
  </Tooltip>
</template>
