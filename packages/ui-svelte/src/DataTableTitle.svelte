<script lang="ts" generics="Row">
  import type { DataTableTitleProps } from "./data-table";
  import { dataTableGutter } from "./data-table-state.svelte";

  let { table, as = "h1", size, children }: DataTableTitleProps<Row> = $props();
</script>

<svelte:element
  this={as}
  class="zx-data-table-title"
  data-zx-size={size}
  style:--zx-dt-gutter={`${dataTableGutter(table)}px`}
>
  {@render children?.()}
</svelte:element>
