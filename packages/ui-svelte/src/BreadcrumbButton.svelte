<script lang="ts">
  import { breadcrumbButtonAttrs } from "@zerx-ui/core/breadcrumb";
  import { mergeProps, type ChildProps } from "./adapter.svelte";
  import type { BreadcrumbButtonProps } from "./breadcrumb";
  import BreadcrumbContent from "./BreadcrumbContent.svelte";
  import BreadcrumbCrumb from "./BreadcrumbCrumb.svelte";
  import { breadcrumbCrumbContext } from "./context";

  let { label, disabled, icon, children, ref = $bindable(), ...rest }: BreadcrumbButtonProps = $props();

  // `BreadcrumbEllipsis` 放在里面且没有文字时,按钮给默认的可访问名称。
  let ellipsis = $state(false);
  breadcrumbCrumbContext.set((present) => {
    ellipsis = present;
  });

  const attrs = $derived(
    breadcrumbButtonAttrs({ label, ellipsisOnly: ellipsis && !children, disabled: disabled ?? undefined }),
  );
  const menuOpen = $derived(rest["aria-expanded"] === true || rest["aria-expanded"] === "true");
</script>

<BreadcrumbCrumb text={children} {menuOpen}>
  {#snippet element(props: ChildProps)}
    <button bind:this={ref} {...mergeProps(props, rest, { ...attrs })}><BreadcrumbContent {icon} {children} /></button>
  {/snippet}
</BreadcrumbCrumb>
