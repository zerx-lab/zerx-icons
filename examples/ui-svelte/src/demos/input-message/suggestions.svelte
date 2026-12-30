<script lang="ts">
  import { InputMessage } from "@zerx-ui/svelte";

  const suggestions = [
    "Summarize the last release notes",
    "Draft a reply to the design review",
    "Explain how the spring tiers differ",
    "Plan the next sprint in five bullets",
  ];

  let value = $state("");
  let sent = $state.raw(["Make this composer feel lighter"]);
</script>

<div style="display: flex; flex-direction: column; justify-content: flex-start; width: 100%; max-width: 520px; height: 320px">
  <InputMessage
    bind:value
    placeholderSuggestion="What changed since yesterday?"
    {suggestions}
    history={sent}
    onSend={(text) => {
      sent = [...sent, text];
      value = "";
    }}
  />
</div>
