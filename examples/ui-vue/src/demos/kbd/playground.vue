<script setup lang="ts">
import { KbdGroup } from "@zerx-ui/vue";

const props = withDefaults(defineProps<{ keys?: string; tone?: "default" | "inverted" }>(), {
  keys: "mod+shift+p",
  tone: "default",
});
</script>

<template>
  <div
    :style="{
      display: 'inline-flex',
      padding: '12px',
      borderRadius: '8px',
      background: props.tone === 'inverted' ? 'var(--zx-foreground)' : undefined,
    }"
  >
    <KbdGroup :keys="props.keys" :tone="props.tone" />
  </div>
</template>
