<script setup lang="ts">
import {
  ChatMessage,
  InputMessage,
  MessageScroller,
  MessageScrollerButton,
  MessageScrollerContent,
  MessageScrollerItem,
  ThinkingIndicator,
  type InputMessageStatus,
} from "@zerx-ui/vue";
import { onWatcherCleanup, shallowRef, watch } from "vue";

const REPLY =
  "The spring tiers are picked by the size of the moving surface. Small things such as hover fills and tooltips use the fast tier. Selection indicators and switches use the moderate tier. Dialogs use the slow tier, because a large surface needs more time to read as one object. Exits are shorter than entrances and never bounce, and with reduced motion only the fades remain.".split(
    " ",
  );

const HISTORY = [
  { from: "user" as const, text: "What changed since yesterday?" },
  { from: "assistant" as const, text: "Two fixes landed: the composer keeps focus after sending, and long file names no longer push the buttons out." },
  { from: "user" as const, text: "Anything left before the release?" },
  { from: "assistant" as const, text: "Only the release notes. The checks are green and the icons have been reviewed in both themes." },
];

const turns = shallowRef<{ from: "user" | "assistant"; text: string }[]>(HISTORY);
const status = shallowRef<InputMessageStatus>("idle");
const words = shallowRef(0);
const value = shallowRef("");

watch([status, words], () => {
  if (status.value !== "submitted" && status.value !== "streaming") return;
  const timer = setTimeout(
    () => {
      const next = status.value === "submitted" ? 1 : words.value + 1;
      if (next > REPLY.length) {
        status.value = "idle";
        return;
      }
      const text = REPLY.slice(0, next).join(" ");
      const before = status.value === "submitted" ? turns.value : turns.value.slice(0, -1);
      turns.value = [...before, { from: "assistant", text }];
      status.value = "streaming";
      words.value = next;
    },
    status.value === "submitted" ? 600 : 45,
  );
  onWatcherCleanup(() => clearTimeout(timer));
});

function send(text: string): void {
  turns.value = [...turns.value, { from: "user", text }];
  value.value = "";
  status.value = "submitted";
}
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; width: 100%; max-width: 520px; height: 440px">
    <MessageScroller style="flex: 1">
      <MessageScrollerContent :busy="status === 'streaming'" style="gap: 12px; padding: 4px 0">
        <MessageScrollerItem v-for="(turn, index) in turns" :key="index" :anchor="turn.from === 'user'">
          <ChatMessage :from="turn.from">{{ turn.text }}</ChatMessage>
        </MessageScrollerItem>
        <ThinkingIndicator v-if="status === 'submitted'" />
      </MessageScrollerContent>
      <MessageScrollerButton />
    </MessageScroller>
    <InputMessage v-model:value="value" :status="status" @stop="status = 'idle'" @send="send" />
  </div>
</template>
