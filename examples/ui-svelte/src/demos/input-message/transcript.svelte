<script lang="ts">
  import {
    ChatMessage,
    InputMessage,
    MessageScroller,
    MessageScrollerButton,
    MessageScrollerContent,
    MessageScrollerItem,
    ThinkingIndicator,
    type InputMessageStatus,
  } from "@zerx-ui/svelte";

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

  let turns = $state.raw<{ from: "user" | "assistant"; text: string }[]>(HISTORY);
  let status = $state<InputMessageStatus>("idle");
  let words = $state(0);
  let value = $state("");

  $effect(() => {
    const current = status;
    const count = words;
    if (current !== "submitted" && current !== "streaming") return;
    const timer = setTimeout(
      () => {
        const next = current === "submitted" ? 1 : count + 1;
        if (next > REPLY.length) {
          status = "idle";
          return;
        }
        const text = REPLY.slice(0, next).join(" ");
        turns = [...(current === "submitted" ? turns : turns.slice(0, -1)), { from: "assistant", text }];
        status = "streaming";
        words = next;
      },
      current === "submitted" ? 600 : 45,
    );
    return () => clearTimeout(timer);
  });
</script>

<div style="display: flex; flex-direction: column; gap: 8px; width: 100%; max-width: 520px; height: 440px">
  <MessageScroller style="flex: 1">
    <MessageScrollerContent busy={status === "streaming"} style="gap: 12px; padding: 4px 0">
      {#each turns as turn, index (index)}
        <MessageScrollerItem anchor={turn.from === "user"}>
          <ChatMessage from={turn.from}>{turn.text}</ChatMessage>
        </MessageScrollerItem>
      {/each}
      {#if status === "submitted"}<ThinkingIndicator />{/if}
    </MessageScrollerContent>
    <MessageScrollerButton />
  </MessageScroller>
  <InputMessage
    bind:value
    {status}
    onStop={() => (status = "idle")}
    onSend={(text) => {
      turns = [...turns, { from: "user", text }];
      value = "";
      status = "submitted";
    }}
  />
</div>
