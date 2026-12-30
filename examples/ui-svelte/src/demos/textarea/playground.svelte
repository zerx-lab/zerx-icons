<script lang="ts">
  import { Textarea } from "@zerx-ui/svelte";

  let {
    size = "default",
    placeholder = "Type your message here.",
    invalid = false,
    disabled = false,
    readOnly = false,
  }: {
    size?: "default" | "compact";
    placeholder?: string;
    invalid?: boolean;
    disabled?: boolean;
    readOnly?: boolean;
  } = $props();
</script>

<div style="width: 384px; max-width: 100%">
  <Textarea {size} {placeholder} {invalid} {disabled} {readOnly} ariaLabel="Message" />
</div>
