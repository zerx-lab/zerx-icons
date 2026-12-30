<script setup lang="ts">
import { Button, Confirmation, type ConfirmationState } from "@zerx-ui/vue";
import { ref } from "vue";

const state = ref<ConfirmationState>("requested");
</script>

<template>
  <div style="display: flex; flex-direction: column; align-items: center; gap: 12px; width: 100%; max-width: 480px">
    <Confirmation
      title="Run cargo build?"
      description="Compiles the whole workspace. Takes about a minute."
      :state="state"
      @approve="state = 'approved'"
      @deny="state = 'denied'"
    />
    <Button
      variant="ghost"
      size="compact"
      :style="{ visibility: state === 'requested' ? 'hidden' : 'visible' }"
      @click="state = 'requested'"
    >Ask again</Button>
  </div>
</template>
