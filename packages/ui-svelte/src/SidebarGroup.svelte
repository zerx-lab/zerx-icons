<script lang="ts">
  import { sidebarCollapseBehavior, sidebarPart } from "@zerx-ui/core/sidebar";
  import { behavior, controllable } from "./adapter.svelte";
  import { sidebarGroupContext } from "./context";
  import type { SidebarGroupProps, SidebarGroupValue } from "./sidebar";

  let {
    collapsible = false,
    open = $bindable(),
    defaultOpen = true,
    onOpenChange,
    header,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: SidebarGroupProps = $props();

  const current = controllable(
    () => open,
    (next) => {
      open = next;
    },
    () => defaultOpen,
    (next) => onOpenChange?.(next),
  );
  const uid = $props.id();
  const id = `zx-${uid}`;
  const group: SidebarGroupValue = {
    id,
    get open() {
      return current.current;
    },
    toggle() {
      current.current = !current.current;
    },
  };
  sidebarGroupContext.set({
    get current() {
      return collapsible ? group : null;
    },
  });

  const collapse = behavior(sidebarCollapseBehavior, () => ({ open: current.current }));
  const attrs = sidebarPart("group");
</script>

<div
  bind:this={ref}
  {...rest}
  {...attrs}
  class={[attrs.class, className]}
  data-collapsible={collapsible ? "" : undefined}
  data-state={collapsible && !current.current ? "closed" : "open"}
>
  {#if header}
    <div data-part="group-header">
      {@render header()}
    </div>
  {/if}
  {#if collapsible}
    <div {...sidebarPart("collapse")} {id} data-open={String(current.current)} {@attach collapse}>
      <div data-part="collapse-content">
        {@render children?.()}
      </div>
    </div>
  {:else}
    {@render children?.()}
  {/if}
</div>
