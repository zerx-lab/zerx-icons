<script lang="ts">
  import { tableHeadAttrs } from "@zerx-ui/core/table";
  import { mergeProps } from "./adapter.svelte";
  import type { TableHeadProps } from "./table";

  let { hoverIndex, align, width, style, children, ref = $bindable(), ...rest }: TableHeadProps = $props();

  // 定宽列三个都要给:只给宽度时自动表格布局仍会把它压窄。
  const size = $derived(width === undefined ? undefined : `${width}px`);
</script>

<th
  bind:this={ref}
  {...mergeProps(rest, { ...tableHeadAttrs({ hoverIndex, align }) })}
  {style}
  style:inline-size={size}
  style:min-inline-size={size}
  style:max-inline-size={size}
>
  {@render children?.()}
</th>
