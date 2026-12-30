<script lang="ts">
  import { breadcrumbEllipsisAttrs } from "@zerx-ui/core/breadcrumb";
  import { dots } from "@zerx-ui/core/glyphs";
  import type { BreadcrumbEllipsisProps } from "./breadcrumb";
  import { breadcrumbCrumbContext } from "./context";
  import Icon from "./Icon.svelte";

  let { ref = $bindable(), ...rest }: BreadcrumbEllipsisProps = $props();

  const present = breadcrumbCrumbContext.get();
  $effect.pre(() => {
    present?.(true);
    return () => present?.(false);
  });
</script>

<span bind:this={ref} {...rest} {...breadcrumbEllipsisAttrs()}>
  <Icon glyph={dots} />
  <span data-part="sr">More</span>
</span>
