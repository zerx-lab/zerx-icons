<script setup lang="ts">
import {
  Button,
  ChatMessage,
  InputMessage,
  InputMessageAttach,
  MessageScroller,
  MessageScrollerButton,
  MessageScrollerContent,
  MessageScrollerItem,
} from "@zerx-ui/vue";
import { shallowRef } from "vue";
import { brief, photo } from "./sample-files.ts";

interface Sent {
  id: number;
  text: string;
  files: File[];
}

const value = shallowRef("");
const files = shallowRef([photo, brief]);
const sent = shallowRef<Sent[]>([]);

function reset(): void {
  value.value = "";
  files.value = [photo, brief];
  sent.value = [];
}

function send(text: string, attached: File[]): void {
  sent.value = [...sent.value, { id: sent.value.length, text, files: attached }];
  value.value = "";
  files.value = [];
}
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; width: 100%; max-width: 520px; height: 400px">
    <div style="display: flex; justify-content: flex-end">
      <Button variant="ghost" size="compact" @click="reset">Reset</Button>
    </div>
    <MessageScroller style="flex: 1">
      <MessageScrollerContent style="gap: 12px; padding: 4px 0">
        <MessageScrollerItem v-for="message in sent" :key="message.id" anchor>
          <ChatMessage from="user" :files="message.files">{{ message.text }}</ChatMessage>
        </MessageScrollerItem>
      </MessageScrollerContent>
      <MessageScrollerButton />
    </MessageScroller>
    <InputMessage v-model:value="value" v-model:files="files" @send="send">
      <template #leftSlot><InputMessageAttach /></template>
    </InputMessage>
  </div>
</template>
