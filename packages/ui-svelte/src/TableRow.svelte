<script lang="ts">
  import { tableRowAttrs } from "@zerx-ui/core/table";
  import { mergeProps } from "./adapter.svelte";
  import { tableSelectionContext } from "./context";
  import type { TableRowProps } from "./table";

  let { index, keepRule, children, ref = $bindable(), ...rest }: TableRowProps = $props();

  const isSelected = tableSelectionContext.get();
  const selected = $derived(index !== undefined && (isSelected?.(index) ?? false));
</script>

<tr bind:this={ref} {...mergeProps(rest, { ...tableRowAttrs({ index, selected, keepRule }) })}>
  {@render children?.()}
</tr>
