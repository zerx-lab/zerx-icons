<script setup lang="ts">
import { commandMenuShortcutProps } from "./command-menu.props.ts";
import KbdGroup from "./KbdGroup.vue";

const props = defineProps(commandMenuShortcutProps);
</script>

<template>
  <KbdGroup data-part="shortcut" :keys="props.keys" />
</template>
