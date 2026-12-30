<script lang="ts">
  import { Button, ChatMessage, InputMessage } from "@zerx-ui/svelte";

  let value = $state("");
  let sent = $state.raw<string[]>([]);
</script>

<div style="display: flex; flex-direction: column; justify-content: flex-end; gap: 8px; width: 100%; max-width: 520px; height: 240px">
  <div data-zx-scroll="" style="display: flex; flex-direction: column; gap: 8px; min-height: 0; overflow-y: auto">
    {#each sent as text, index (index)}
      <ChatMessage from="user">{text}</ChatMessage>
    {/each}
  </div>
  {#if sent.length > 0}
    <div style="display: flex; justify-content: flex-end">
      <Button variant="ghost" size="compact" onClick={() => (sent = [])}>Clear</Button>
    </div>
  {/if}
  <InputMessage
    bind:value
    onSend={(text) => {
      sent = [...sent, text];
      value = "";
    }}
  />
</div>
