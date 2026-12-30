<script setup lang="ts">
import { Button, Textarea } from "@zerx-ui/vue";
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; width: 384px; max-width: 100%">
    <Textarea placeholder="Type your message here." aria-label="Message" />
    <Button>Send message</Button>
  </div>
</template>
