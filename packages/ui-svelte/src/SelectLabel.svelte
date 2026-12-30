<script lang="ts">
  import { menuLabelAttrs } from "@zerx-ui/core/menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/select.css";
  import { selectCollectContext, selectGroupContext } from "./context";
  import type { SelectLabelProps } from "./select";

  let { children, ref = $bindable(), ...rest }: SelectLabelProps = $props();

  const id = selectGroupContext.get();
  const collecting = selectCollectContext.get();
</script>

{#if !collecting}
  <div bind:this={ref} {id} {...rest} {...menuLabelAttrs()}>{@render children?.()}</div>
{/if}
