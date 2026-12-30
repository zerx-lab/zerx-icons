<script lang="ts">
  import { menuSeparatorAttrs } from "@zerx-ui/core/menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/select.css";
  import { selectCollectContext } from "./context";
  import type { SelectSeparatorProps } from "./select";

  let { ref = $bindable(), ...rest }: SelectSeparatorProps = $props();

  const collecting = selectCollectContext.get();
</script>

{#if !collecting}
  <div bind:this={ref} {...rest} {...menuSeparatorAttrs()}></div>
{/if}
