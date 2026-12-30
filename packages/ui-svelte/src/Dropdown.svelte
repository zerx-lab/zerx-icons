<script lang="ts">
  import { createDropdownMenu, dropdownAttrs, dropdownBehavior, menuSurface } from "@zerx-ui/core/dropdown";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dropdown.css";
  import { behavior } from "./adapter.svelte";
  import { menuPanelContext, surfaceContext } from "./context";
  import type { DropdownProps } from "./dropdown";

  let {
    "aria-label": ariaLabel,
    multiple = false,
    size,
    children,
    class: className,
    ref = $bindable(),
    ...rest
  }: DropdownProps = $props();

  const substrate = surfaceContext.get();
  surfaceContext.set(() => menuSurface(substrate?.()));

  const menu = createDropdownMenu();
  menuPanelContext.set({
    menu,
    get multiple() {
      return multiple;
    },
    get size() {
      return size;
    },
    open: undefined,
  });

  const panel = behavior(dropdownBehavior, () => ({ menu, multiple }));
  const attrs = $derived(
    dropdownAttrs({ "aria-label": ariaLabel ?? undefined, multiple, size, substrate: substrate?.() }),
  );
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach panel}>
  {#if multiple}
    <div data-part="merge-layer" aria-hidden="true"></div>
  {:else}
    <div data-part="indicator" aria-hidden="true"></div>
  {/if}
  <div data-part="highlight" aria-hidden="true"></div>
  <div data-part="focus-ring" aria-hidden="true"></div>
  {@render children?.()}
</div>
