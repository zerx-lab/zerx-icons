<script lang="ts">
  import { breadcrumbLinkAttrs } from "@zerx-ui/core/breadcrumb";
  import { mergeProps, type ChildProps } from "./adapter.svelte";
  import type { BreadcrumbLinkProps } from "./breadcrumb";
  import BreadcrumbContent from "./BreadcrumbContent.svelte";
  import BreadcrumbCrumb from "./BreadcrumbCrumb.svelte";

  let { child, icon, children, ref = $bindable(), ...rest }: BreadcrumbLinkProps = $props();
</script>

{#snippet content()}
  <BreadcrumbContent {icon} {children} />
{/snippet}

<BreadcrumbCrumb text={children}>
  {#snippet element(props: ChildProps)}
    {#if child}
      {@render child(mergeProps(props, rest, { ...breadcrumbLinkAttrs() }), content)}
    {:else}
      <a bind:this={ref} {...mergeProps(props, rest, { ...breadcrumbLinkAttrs() })}>{@render content()}</a>
    {/if}
  {/snippet}
</BreadcrumbCrumb>
