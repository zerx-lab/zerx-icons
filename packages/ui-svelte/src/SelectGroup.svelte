<script lang="ts">
  import { selectGroupAttrs } from "@zerx-ui/core/select";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/select.css";
  import { selectCollectContext, selectGroupContext } from "./context";
  import type { SelectGroupProps } from "./select";

  let { children, ref = $bindable(), ...rest }: SelectGroupProps = $props();

  const uid = $props.id();
  const id = `zx-${uid}`;
  selectGroupContext.set(id);
  const collecting = selectCollectContext.get();
</script>

{#if collecting}
  {@render children?.()}
{:else}
  <div bind:this={ref} {...rest} {...selectGroupAttrs(id)}>{@render children?.()}</div>
{/if}
