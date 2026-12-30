<script lang="ts">
  import { toolbarSeparatorAttrs } from "@zerx-ui/core/toolbar";
  import { toolbarContext } from "./context";
  import type { ToolbarSeparatorProps } from "./toolbar";

  let { ref = $bindable(), ...rest }: ToolbarSeparatorProps = $props();

  const toolbar = toolbarContext.get();
</script>

<div bind:this={ref} {...rest} {...toolbarSeparatorAttrs({ orientation: toolbar?.orientation })}></div>
