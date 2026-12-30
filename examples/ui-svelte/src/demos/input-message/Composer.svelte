<!-- playground 示例的输入框。 -->
<script lang="ts">
  import { Button, InputMessage, InputMessageAttach } from "@zerx-ui/svelte";
  import { untrack } from "svelte";
  import { brief, photo } from "./sample-files.ts";

  const SUGGESTIONS = [
    "Summarize the last release notes",
    "Draft a reply to the design review",
    "Explain how the spring tiers differ",
    "Plan the next sprint in five bullets",
  ];
  const HISTORY = ["Make this composer feel lighter"];

  let {
    suggestion = true,
    suggestions = true,
    history = true,
    attachments = false,
    minRows = 1,
    maxRows = 8,
    placeholder = "Ask anything…",
    disabled = false,
    leftSlot = true,
    rightSlot = false,
    status = "off",
  }: {
    suggestion?: boolean;
    suggestions?: boolean;
    history?: boolean;
    attachments?: boolean;
    minRows?: number;
    maxRows?: number;
    placeholder?: string;
    disabled?: boolean;
    leftSlot?: boolean;
    rightSlot?: boolean;
    status?: "off" | "idle" | "streaming";
  } = $props();

  let value = $state("");
  let files = $state.raw(untrack(() => (attachments ? [photo, brief] : [])));
  let sent = $state.raw(HISTORY);
</script>

{#snippet attach()}<InputMessageAttach />{/snippet}

{#snippet balanced()}
  <Button variant="ghost" size="compact">Balanced</Button>
{/snippet}

<InputMessage
  bind:value
  bind:files
  defaultQueue={[]}
  status={status === "off" ? undefined : status}
  onStop={status === "off" ? undefined : () => {}}
  {minRows}
  {maxRows}
  {placeholder}
  {disabled}
  placeholderSuggestion={suggestion ? "What changed since yesterday?" : undefined}
  suggestions={suggestions ? SUGGESTIONS : undefined}
  history={history ? sent : undefined}
  leftSlot={leftSlot ? attach : undefined}
  rightSlot={rightSlot ? balanced : undefined}
  onSend={(text) => {
    if (text) sent = [...sent, text];
    value = "";
    files = [];
  }}
/>
