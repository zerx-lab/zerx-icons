<script lang="ts">
  import { plus } from "@zerx-ui/core/glyphs";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import type { InputMessageAttachProps } from "./input-message";
  import Tooltip from "./Tooltip.svelte";

  let { accept, label = "Attach files", children: icon, ...rest }: InputMessageAttachProps = $props();
</script>

<Tooltip content={label}>
  {#snippet child(props)}
    <Button {...rest} {...props} variant="ghost" size="icon-compact" {label} data-part="attach" data-accept={accept}>
      {#if icon}{@render icon()}{:else}<Icon glyph={plus} />{/if}
    </Button>
  {/snippet}
</Tooltip>
