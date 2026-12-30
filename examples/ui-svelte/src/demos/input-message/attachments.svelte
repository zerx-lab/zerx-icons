<script lang="ts">
  import {
    Button,
    ChatMessage,
    InputMessage,
    InputMessageAttach,
    MessageScroller,
    MessageScrollerButton,
    MessageScrollerContent,
    MessageScrollerItem,
  } from "@zerx-ui/svelte";
  import { brief, photo } from "./sample-files.ts";

  interface Sent {
    id: number;
    text: string;
    files: File[];
  }

  let value = $state("");
  let files = $state.raw([photo, brief]);
  let sent = $state.raw<Sent[]>([]);

  function reset(): void {
    value = "";
    files = [photo, brief];
    sent = [];
  }
</script>

{#snippet attach()}<InputMessageAttach />{/snippet}

<div style="display: flex; flex-direction: column; gap: 8px; width: 100%; max-width: 520px; height: 400px">
  <div style="display: flex; justify-content: flex-end">
    <Button variant="ghost" size="compact" onClick={reset}>Reset</Button>
  </div>
  <MessageScroller style="flex: 1">
    <MessageScrollerContent style="gap: 12px; padding: 4px 0">
      {#each sent as message (message.id)}
        {#snippet body()}{message.text}{/snippet}
        <MessageScrollerItem anchor>
          <!-- 只发附件时不传正文,否则会多出一个空气泡。 -->
          <ChatMessage from="user" files={message.files} children={message.text ? body : undefined} />
        </MessageScrollerItem>
      {/each}
    </MessageScrollerContent>
    <MessageScrollerButton />
  </MessageScroller>
  <InputMessage
    bind:value
    bind:files
    leftSlot={attach}
    onSend={(text, attached) => {
      sent = [...sent, { id: sent.length, text, files: attached }];
      value = "";
      files = [];
    }}
  />
</div>
