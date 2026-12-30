<script setup lang="ts">
import { Button, ChatMessage, InputMessage } from "@zerx-ui/vue";
import { shallowRef } from "vue";

const value = shallowRef("");
const sent = shallowRef<string[]>([]);

function send(text: string): void {
  sent.value = [...sent.value, text];
  value.value = "";
}
</script>

<template>
  <div style="display: flex; flex-direction: column; justify-content: flex-end; gap: 8px; width: 100%; max-width: 520px; height: 240px">
    <div data-zx-scroll="" style="display: flex; flex-direction: column; gap: 8px; min-height: 0; overflow-y: auto">
      <ChatMessage v-for="(text, index) in sent" :key="index" from="user">{{ text }}</ChatMessage>
    </div>
    <div v-if="sent.length > 0" style="display: flex; justify-content: flex-end">
      <Button variant="ghost" size="compact" @click="sent = []">Clear</Button>
    </div>
    <InputMessage v-model:value="value" @send="send" />
  </div>
</template>
