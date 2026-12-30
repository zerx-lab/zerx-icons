<script lang="ts">
  import { ChatMessage } from "@zerx-ui/svelte";
  import { photo } from "../input-message/sample-files.ts";
</script>

<div style="display: flex; flex-direction: column; gap: 8px; width: 100%; max-width: 480px">
  <ChatMessage from="user" files={[photo]}>Can you use this as my avatar?</ChatMessage>
  <ChatMessage from="assistant">Yes, it crops cleanly into a circle.</ChatMessage>
</div>
