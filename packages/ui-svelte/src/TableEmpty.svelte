<script lang="ts">
  import { tableEmptyStyle } from "@zerx-ui/core/table";
  import type { TableEmptyProps } from "./table";

  let { columns, title, description, action, rows, children, ref = $bindable(), ...rest }: TableEmptyProps = $props();
</script>

<tr bind:this={ref} {...rest} data-part="empty-row">
  <td data-part="empty" colspan={columns} style:--zx-table-empty-rows={tableEmptyStyle(rows)["--zx-table-empty-rows"]}>
    <div data-part="empty-content">
      {#if title}<p data-part="empty-title">{title}</p>{/if}
      {#if description}<p data-part="empty-description">{description}</p>{/if}
      {@render children?.()}
      {#if action}<div data-part="empty-action">{@render action()}</div>{/if}
    </div>
  </td>
</tr>
