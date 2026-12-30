<script setup lang="ts">
import { provide } from "vue";
import { macKey, platformRef, shortcutPlatformProps } from "./kbd.props.ts";

const props = defineProps(shortcutPlatformProps);
defineSlots<{ default?(): unknown }>();

provide(macKey, platformRef(() => props.mac ?? true));
</script>

<template>
  <slot />
</template>
