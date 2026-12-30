<script lang="ts">
  import { Input } from "@zerx-ui/svelte";

  let {
    type = "text",
    size = "default",
    placeholder = "Type something",
    invalid = false,
    disabled = false,
    readOnly = false,
  }: {
    type?: "text" | "email" | "password" | "number" | "file";
    size?: "default" | "compact";
    placeholder?: string;
    invalid?: boolean;
    disabled?: boolean;
    readOnly?: boolean;
  } = $props();
</script>

<div style="width: 320px; max-width: 100%">
  {#key type}
    <Input {type} {size} {placeholder} {invalid} {disabled} {readOnly} ariaLabel="Playground" />
  {/key}
</div>
