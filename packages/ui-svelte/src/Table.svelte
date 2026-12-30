<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/table.css";
  import { tableAttrs, tableBehavior, type TableBehaviorOptions } from "@zerx-ui/core/table";
  import type { Snippet } from "svelte";
  import type { HTMLTableAttributes } from "svelte/elements";
  import { behavior } from "./adapter.svelte";
  import { tableSelectionContext } from "./context";
  import type { TableProps } from "./table";

  let {
    size,
    selectedIndices,
    snapKey,
    // 以下几项是 DataTable 与 Table 之间的内部接口,不是公共 API。
    fastSelection,
    openHead,
    hideHeadHighlight,
    onHighlightFrame,
    marker,
    tableProps,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: TableProps &
    Omit<TableBehaviorOptions, "snapKey"> & {
      /** 随行高亮一起滑动的标记。 */
      marker?: Snippet;
      tableProps?: HTMLTableAttributes;
    } = $props();

  const selected = $derived(new Set(selectedIndices));
  tableSelectionContext.set((index) => selected.has(index));
  const table = behavior(tableBehavior, () => ({
    snapKey,
    fastSelection,
    openHead,
    hideHeadHighlight,
    onHighlightFrame,
  }));
  const attrs = $derived(tableAttrs({ size }));
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach table}>
  <div data-part="merge-layer" aria-hidden="true"></div>
  <div data-part="highlight" aria-hidden="true">{@render marker?.()}</div>
  <div data-part="head-highlight" aria-hidden="true"></div>
  <table {...tableProps} data-part="table">
    {@render children?.()}
  </table>
</div>
