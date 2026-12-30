<script lang="ts">
  import type { BannerPartProps } from "./banner";
  import { bannerDescribedContext } from "./context";

  let { children, ref = $bindable(), ...rest }: BannerPartProps = $props();

  const described = bannerDescribedContext.get();
  $effect(() => {
    described?.(true);
    return () => described?.(false);
  });
</script>

<div bind:this={ref} {...rest} data-part="description">{@render children?.()}</div>
