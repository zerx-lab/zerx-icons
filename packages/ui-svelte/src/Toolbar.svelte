<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/button.css";
  import "@zerx-ui/core/styles/toolbar.css";
  import { toolbarAttrs, toolbarBehavior } from "@zerx-ui/core/toolbar";
  import { behavior } from "./adapter.svelte";
  import { toolbarContext } from "./context";
  import type { ToolbarProps } from "./toolbar";
  import TooltipGroup from "./TooltipGroup.svelte";

  let {
    label,
    orientation = "horizontal",
    loop = true,
    variant,
    size,
    tooltipSide,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: ToolbarProps = $props();

  toolbarContext.set({
    get orientation() {
      return orientation;
    },
    get tooltipSide() {
      return tooltipSide ?? (orientation === "vertical" ? "right" : "top");
    },
  });

  const root = behavior(toolbarBehavior, () => ({ orientation, loop }));
  const attrs = $derived(toolbarAttrs({ label, orientation, variant, size }));
</script>

<TooltipGroup>
  <div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach root}>
    <div data-part="highlight" aria-hidden="true"></div>
    {@render children?.()}
  </div>
</TooltipGroup>
