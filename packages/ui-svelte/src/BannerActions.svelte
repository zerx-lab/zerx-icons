<script lang="ts">
  import type { BannerPartProps } from "./banner";

  let { children, ref = $bindable(), ...rest }: BannerPartProps = $props();
</script>

<div bind:this={ref} {...rest} data-part="actions">{@render children?.()}</div>
