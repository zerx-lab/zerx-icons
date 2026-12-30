<script lang="ts">
  import { InputCopy, type InputCopyAlign, type InputCopyVariant } from "@zerx-ui/svelte";

  let {
    value = "npm install @zerx-ui/react",
    label = "Install command",
    variant = "icon",
    align = "right",
    size = "default",
    disabled = false,
  }: {
    value?: string;
    label?: string;
    variant?: InputCopyVariant;
    align?: InputCopyAlign;
    size?: "default" | "compact";
    disabled?: boolean;
  } = $props();
</script>

<div style="width: 288px; max-width: 100%">
  {#key variant}
    <InputCopy {value} label={label || undefined} {variant} {align} {size} {disabled} />
  {/key}
</div>
