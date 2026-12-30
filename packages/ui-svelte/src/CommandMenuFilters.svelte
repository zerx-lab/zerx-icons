<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/command-menu.css";
  import type { CommandMenuFiltersProps } from "./command-menu";

  let { children, ref = $bindable(), ...rest }: CommandMenuFiltersProps = $props();
</script>

<div bind:this={ref} {...rest} data-part="filters" data-zx-size="compact">{@render children?.()}</div>
