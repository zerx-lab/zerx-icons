<script lang="ts">
  import { Button, ChatMessage } from "@zerx-ui/svelte";
  import { photo } from "../input-message/sample-files.ts";

  let {
    from = "user",
    text = "This one is from you.",
    time = "Monday 9:12 AM",
    actions = true,
    files = false,
    thumbnailSize = 64,
    animateEntrance = true,
  }: {
    from?: "user" | "assistant";
    text?: string;
    time?: string;
    actions?: boolean;
    files?: boolean;
    thumbnailSize?: number;
    animateEntrance?: boolean;
  } = $props();
</script>

{#snippet body()}{text}{/snippet}

{#snippet copyAction()}
  <Button variant="ghost" size="icon-compact" label="Copy message">
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
      <path d="M11 9h7a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-7a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2zM5 15a1 1 0 0 1-1-1V6a2 2 0 0 1 2-2h8a1 1 0 0 1 1 1" />
    </svg>
  </Button>
{/snippet}

<div style="display: flex; flex-direction: column; width: 100%; max-width: 480px">
  <!-- 进场只在挂载时播放,换了开关或发送方就重新挂载。 -->
  {#key `${from}-${animateEntrance}`}
    <ChatMessage
      {from}
      time={time || undefined}
      files={files ? [photo] : undefined}
      {thumbnailSize}
      {animateEntrance}
      actions={actions ? copyAction : undefined}
      children={text ? body : undefined}
    />
  {/key}
</div>
