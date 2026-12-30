<script setup lang="ts">
import { InputCopy } from "@zerx-ui/vue";
import { ref } from "vue";

const count = ref(0);
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; width: 288px; max-width: 100%">
    <InputCopy label="Share link" value="https://ui.zerx.dev/components/input-copy" @copy="count++" />
    <span class="zx-type-caption" style="color: var(--zx-muted-foreground); padding-inline-start: 4px">
      Copied {{ count }} {{ count === 1 ? "time" : "times" }}
    </span>
  </div>
</template>
