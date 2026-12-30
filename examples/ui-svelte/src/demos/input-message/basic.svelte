<script lang="ts">
  import { InputMessage } from "@zerx-ui/svelte";

  let value = $state("");
  let sent = $state("");
</script>

<div style="display: flex; flex-direction: column; gap: 12px; width: 100%; max-width: 520px">
  <p style="margin: 0; font-size: 13px; color: var(--zx-muted-foreground)">
    {sent ? `You sent: ${sent}` : "Nothing sent yet."}
  </p>
  <InputMessage
    bind:value
    onSend={(text) => {
      sent = text;
      value = "";
    }}
  />
</div>
