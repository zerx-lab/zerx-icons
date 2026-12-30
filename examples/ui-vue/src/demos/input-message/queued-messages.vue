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
  QueuedStack,
  ThinkingIndicator,
  queuedStackHeight,
  type InputMessageStatus,
  type QueuedMessage,
} from "@zerx-ui/vue";
import { onWatcherCleanup, shallowRef, watch } from "vue";
import { brief, photo } from "./sample-files.ts";

const REPLY =
  "Sure. I will start with the frame, then tune the spacing between the field and the action row so the composer reads as one surface.".split(
    " ",
  );

const WAITING: QueuedMessage[] = [
  { id: "mockups", text: "Match these mockups", files: [photo, brief] },
  { id: "spacing", text: "Tighten the spacing", files: [] },
  { id: "contrast", text: "Check color contrast across the dashboard and propose token values that pass", files: [] },
];

interface Turn {
  id: number;
  from: "user" | "assistant";
  text: string;
  files?: File[];
}

const playing = shallowRef(false);
const run = shallowRef(0);

const turns = shallowRef<Turn[]>([]);
const status = shallowRef<InputMessageStatus>("submitted");
const words = shallowRef(0);
const queue = shallowRef<QueuedMessage[]>([]);
const value = shallowRef("");
const files = shallowRef<File[]>([]);

/** 对话回到开头;界面按 `run` 整段重建。 */
function start(): void {
  turns.value = [{ id: 0, from: "user", text: "Make this composer feel lighter" }];
  status.value = "submitted";
  words.value = 0;
  queue.value = WAITING;
  value.value = "";
  files.value = [];
}
start();

function reset(): void {
  playing.value = false;
  run.value++;
  start();
}

function append(turn: Omit<Turn, "id">): void {
  turns.value = [...turns.value, { ...turn, id: turns.value.length }];
}

// 假回复:先想 4 秒,再每 150ms 出一个词。
watch([playing, status, words, run], () => {
  if (!playing.value) return;
  if (status.value === "submitted") {
    const timer = setTimeout(() => {
      status.value = "streaming";
      words.value = 1;
      append({ from: "assistant", text: REPLY[0] ?? "" });
    }, 4000);
    onWatcherCleanup(() => clearTimeout(timer));
    return;
  }
  if (status.value !== "streaming") return;
  const timer = setTimeout(() => {
    if (words.value >= REPLY.length) {
      status.value = "idle";
      return;
    }
    words.value++;
    const text = REPLY.slice(0, words.value).join(" ");
    turns.value = turns.value.map((turn, index) => (index === turns.value.length - 1 ? { ...turn, text } : turn));
  }, 150);
  onWatcherCleanup(() => clearTimeout(timer));
});

function drop(item: QueuedMessage): void {
  queue.value = queue.value.filter((entry) => entry.id !== item.id);
}

function edit(item: QueuedMessage): void {
  drop(item);
  value.value = item.text;
  files.value = item.files;
}

function send(text: string, attached: File[], meta?: { queuedId?: string }): void {
  append({ from: "user", text, files: attached });
  status.value = "submitted";
  // 出队的消息不动输入框里的草稿。
  if (!meta?.queuedId) {
    value.value = "";
    files.value = [];
  }
}
</script>

<template>
  <div style="display: flex; flex-direction: column; width: 100%; max-width: 520px; height: 408px">
    <div style="display: flex; justify-content: flex-end; gap: 4px; padding-bottom: 8px">
      <Button variant="ghost" size="compact" @click="playing = !playing">{{ playing ? "Pause" : "Play" }}</Button>
      <Button variant="ghost" size="compact" @click="reset">Reset</Button>
    </div>
    <template v-for="id in [run]" :key="id">
      <MessageScroller style="flex: 1">
        <MessageScrollerContent
          :busy="status === 'streaming'"
          :style="{ gap: '12px', paddingBottom: `${queuedStackHeight(queue.length) + 16}px` }"
        >
          <MessageScrollerItem v-for="turn in turns" :key="turn.id" :anchor="turn.from === 'user'">
            <ChatMessage :from="turn.from" :files="turn.files">{{ turn.text }}</ChatMessage>
          </MessageScrollerItem>
          <ThinkingIndicator v-if="status === 'submitted'" />
        </MessageScrollerContent>
        <MessageScrollerButton />
      </MessageScroller>
      <!-- 零高的定位行:叠在输入框上方 8px。 -->
      <div style="position: relative">
        <QueuedStack v-model:queue="queue" :bottom="8" morph-to-message @edit="edit" @remove="drop" />
      </div>
      <InputMessage
        v-model:value="value"
        v-model:files="files"
        v-model:queue="queue"
        :show-queue="false"
        :status="status"
        @stop="status = 'idle'"
        @send="send"
      >
        <template #leftSlot><InputMessageAttach /></template>
      </InputMessage>
    </template>
  </div>
</template>
