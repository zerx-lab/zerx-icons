<script setup lang="ts">
import { inject, onBeforeUnmount, onMounted } from "vue";
import { bannerDescribedKey } from "./banner.props.ts";

defineSlots<{ default?(): unknown }>();

const described = inject(bannerDescribedKey, null);
onMounted(() => described?.(true));
onBeforeUnmount(() => described?.(false));
</script>

<template>
  <div data-part="description"><slot /></div>
</template>
