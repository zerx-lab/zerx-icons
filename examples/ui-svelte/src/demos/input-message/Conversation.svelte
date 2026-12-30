<!-- queued-messages 示例的对话部分,重置时整个重建。 -->
<script lang="ts">
  import {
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
  } from "@zerx-ui/svelte";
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

  let { playing }: { playing: boolean } = $props();

  let turns = $state.raw<Turn[]>([{ id: 0, from: "user", text: "Make this composer feel lighter" }]);
  let status = $state<InputMessageStatus>("submitted");
  let words = $state(0);
  let queue = $state.raw(WAITING);
  let value = $state("");
  let files = $state.raw<File[]>([]);

  function append(turn: Omit<Turn, "id">): void {
    turns = [...turns, { ...turn, id: turns.length }];
  }

  // 假回复:先想 4 秒,再每 150ms 出一个词。
  $effect(() => {
    if (!playing) return;
    if (status === "submitted") {
      const timer = setTimeout(() => {
        status = "streaming";
        words = 1;
        append({ from: "assistant", text: REPLY[0] ?? "" });
      }, 4000);
      return () => clearTimeout(timer);
    }
    if (status !== "streaming") return;
    const count = words;
    const timer = setTimeout(() => {
      if (count >= REPLY.length) {
        status = "idle";
        return;
      }
      words = count + 1;
      const text = REPLY.slice(0, count + 1).join(" ");
      turns = turns.map((turn, index) => (index === turns.length - 1 ? { ...turn, text } : turn));
    }, 150);
    return () => clearTimeout(timer);
  });

  const without = (item: QueuedMessage) => queue.filter((entry) => entry.id !== item.id);
</script>

{#snippet attach()}<InputMessageAttach />{/snippet}

<MessageScroller style="flex: 1">
  <MessageScrollerContent
    busy={status === "streaming"}
    style={`gap: 12px; padding-bottom: ${queuedStackHeight(queue.length) + 16}px`}
  >
    {#each turns as turn (turn.id)}
      {#snippet body()}{turn.text}{/snippet}
      <MessageScrollerItem anchor={turn.from === "user"}>
        <ChatMessage from={turn.from} files={turn.files} children={turn.text ? body : undefined} />
      </MessageScrollerItem>
    {/each}
    {#if status === "submitted"}<ThinkingIndicator />{/if}
  </MessageScrollerContent>
  <MessageScrollerButton />
</MessageScroller>
<!-- 零高的定位行:叠在输入框上方 8px。 -->
<div style="position: relative">
  <QueuedStack
    bind:queue
    bottom={8}
    morphToMessage
    onEdit={(item) => {
      queue = without(item);
      value = item.text;
      files = item.files;
    }}
    onRemove={(item) => (queue = without(item))}
  />
</div>
<InputMessage
  bind:value
  bind:files
  bind:queue
  showQueue={false}
  {status}
  leftSlot={attach}
  onStop={() => (status = "idle")}
  onSend={(text, attached, meta) => {
    append({ from: "user", text, files: attached });
    status = "submitted";
    // 出队的消息不动输入框里的草稿。
    if (!meta?.queuedId) {
      value = "";
      files = [];
    }
  }}
/>
