<script setup lang="ts">
import { InputMessage } from "@zerx-ui/vue";
import { shallowRef } from "vue";

const value = shallowRef("");
const sent = shallowRef("");

function send(text: string): void {
  sent.value = text;
  value.value = "";
}
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 12px; width: 100%; max-width: 520px">
    <p style="margin: 0; font-size: 13px; color: var(--zx-muted-foreground)">
      {{ sent ? `You sent: ${sent}` : "Nothing sent yet." }}
    </p>
    <InputMessage v-model:value="value" @send="send" />
  </div>
</template>
