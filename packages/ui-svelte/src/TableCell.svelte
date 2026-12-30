<script lang="ts">
  import { tableCellAttrs } from "@zerx-ui/core/table";
  import { mergeProps } from "./adapter.svelte";
  import type { TableCellProps } from "./table";

  let { align, children, ref = $bindable(), ...rest }: TableCellProps = $props();
</script>

<td bind:this={ref} {...mergeProps(rest, { ...tableCellAttrs({ align }) })}>
  {@render children?.()}
</td>
