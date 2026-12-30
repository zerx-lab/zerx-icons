<script lang="ts">
  import type { TableHeaderProps } from "./table";

  let { children, ref = $bindable(), ...rest }: TableHeaderProps = $props();
</script>

<thead bind:this={ref} {...rest} data-part="header">
  {@render children?.()}
</thead>
