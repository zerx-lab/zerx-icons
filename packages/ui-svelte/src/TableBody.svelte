<script lang="ts">
  import type { TableBodyProps } from "./table";

  let { children, ref = $bindable(), ...rest }: TableBodyProps = $props();
</script>

<tbody bind:this={ref} {...rest} data-part="body">
  {@render children?.()}
</tbody>
