<script setup lang="ts">
import { Button, KbdGroup } from "@zerx-ui/vue";
</script>

<template>
  <Button>
    Send
    <template #trailingIcon>
      <KbdGroup keys="mod+enter" tone="inverted" />
    </template>
  </Button>
</template>
