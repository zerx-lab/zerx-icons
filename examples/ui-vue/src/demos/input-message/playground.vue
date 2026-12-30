<script setup lang="ts">
import { Button, InputMessage, InputMessageAttach } from "@zerx-ui/vue";
import { shallowRef, watch } from "vue";
import { brief, photo } from "./sample-files.ts";

const props = withDefaults(
  defineProps<{
    suggestion?: boolean;
    suggestions?: boolean;
    history?: boolean;
    attachments?: boolean;
    minRows?: number;
    maxRows?: number;
    placeholder?: string;
    disabled?: boolean;
    leftSlot?: boolean;
    rightSlot?: boolean;
    status?: "off" | "idle" | "streaming";
  }>(),
  {
    suggestion: true,
    suggestions: true,
    history: true,
    attachments: false,
    minRows: 1,
    maxRows: 8,
    placeholder: "Ask anything…",
    disabled: false,
    leftSlot: true,
    rightSlot: false,
    status: "off",
  },
);

const SUGGESTIONS = [
  "Summarize the last release notes",
  "Draft a reply to the design review",
  "Explain how the spring tiers differ",
  "Plan the next sprint in five bullets",
];
const HISTORY = ["Make this composer feel lighter"];

const value = shallowRef("");
const files = shallowRef(props.attachments ? [photo, brief] : []);
const sent = shallowRef(HISTORY);

// 预置附件只在挂载时生效,切换开关要重建。
watch(
  () => props.attachments,
  (attachments) => {
    value.value = "";
    files.value = attachments ? [photo, brief] : [];
    sent.value = HISTORY;
  },
);

function send(text: string): void {
  if (text) sent.value = [...sent.value, text];
  value.value = "";
  files.value = [];
}
</script>

<template>
  <div style="width: 100%; max-width: 520px">
    <InputMessage
      :key="String(props.attachments)"
      v-model:value="value"
      v-model:files="files"
      :default-queue="[]"
      :status="props.status === 'off' ? undefined : props.status"
      :min-rows="props.minRows"
      :max-rows="props.maxRows"
      :placeholder="props.placeholder"
      :disabled="props.disabled"
      :placeholder-suggestion="props.suggestion ? 'What changed since yesterday?' : undefined"
      :suggestions="props.suggestions ? SUGGESTIONS : undefined"
      :history="props.history ? sent : undefined"
      @stop="() => {}"
      @send="send"
    >
      <template v-if="props.leftSlot" #leftSlot><InputMessageAttach /></template>
      <template v-if="props.rightSlot" #rightSlot>
        <Button variant="ghost" size="compact">Balanced</Button>
      </template>
    </InputMessage>
  </div>
</template>
