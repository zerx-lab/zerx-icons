<script setup lang="ts">
import { tableOfContentsAnchorProps } from "./table-of-contents.props.ts";

const props = defineProps(tableOfContentsAnchorProps);
defineSlots<{ default?(): unknown }>();
</script>

<template>
  <div :id="props.id">
    <slot />
  </div>
</template>
