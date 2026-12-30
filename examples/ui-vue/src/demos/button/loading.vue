<script setup lang="ts">
import { Button } from "@zerx-ui/vue";
import { ref, watch } from "vue";

const publishing = ref(false);

watch(publishing, (on, _previous, onCleanup) => {
  if (!on) return;
  const timer = setTimeout(() => (publishing.value = false), 2000);
  onCleanup(() => clearTimeout(timer));
});
</script>

<template>
  <div style="display: flex; flex-wrap: wrap; gap: 8px">
    <Button :loading="publishing" @click="publishing = true">Publish</Button>
    <Button variant="secondary" loading>
      <template #leadingIcon>
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path d="M20 12a8 8 0 0 1-14 5.3M4 12a8 8 0 0 1 14-5.3M18 3v4h-4M6 21v-4h4" />
        </svg>
      </template>
      Syncing
    </Button>
    <Button disabled>Unavailable</Button>
  </div>
</template>
