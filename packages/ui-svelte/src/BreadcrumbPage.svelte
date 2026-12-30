<script lang="ts">
  import { breadcrumbPageAttrs } from "@zerx-ui/core/breadcrumb";
  import { mergeProps, type ChildProps } from "./adapter.svelte";
  import type { BreadcrumbPageProps } from "./breadcrumb";
  import BreadcrumbContent from "./BreadcrumbContent.svelte";
  import BreadcrumbCrumb from "./BreadcrumbCrumb.svelte";

  let { icon, children, ref = $bindable(), ...rest }: BreadcrumbPageProps = $props();
</script>

<BreadcrumbCrumb text={children}>
  {#snippet element(props: ChildProps)}
    <span bind:this={ref} {...mergeProps(props, rest, { ...breadcrumbPageAttrs() })}>
      <BreadcrumbContent {icon} {children} />
    </span>
  {/snippet}
</BreadcrumbCrumb>
