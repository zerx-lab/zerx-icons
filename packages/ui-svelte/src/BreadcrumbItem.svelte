<script lang="ts">
  import { breadcrumbItemAttrs } from "@zerx-ui/core/breadcrumb";
  import type { BreadcrumbItemProps } from "./breadcrumb";

  let { children, ref = $bindable(), ...rest }: BreadcrumbItemProps = $props();
</script>

<li bind:this={ref} {...rest} {...breadcrumbItemAttrs()}>
  {@render children?.()}
</li>
