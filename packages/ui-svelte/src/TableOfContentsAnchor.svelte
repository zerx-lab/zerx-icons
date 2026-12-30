<script lang="ts">
  import type { TableOfContentsAnchorProps } from "./table-of-contents";

  let { children, ref = $bindable(), ...rest }: TableOfContentsAnchorProps = $props();
</script>

<div bind:this={ref} {...rest}>
  {@render children?.()}
</div>
