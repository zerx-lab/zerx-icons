<script lang="ts">
  import {
    accordionAttrs,
    accordionBehavior,
    accordionEmit,
    accordionToggle,
    accordionValues,
  } from "@zerx-ui/core/accordion";
  import "@zerx-ui/core/styles/accordion.css";
  import "@zerx-ui/core/styles/base.css";
  import type { AccordionGroupProps } from "./accordion";
  import { behavior, controllable } from "./adapter.svelte";
  import { accordionContext } from "./context";

  let {
    group,
    highlight,
    type = "single",
    collapsible,
    value = $bindable(),
    defaultValue,
    onValueChange,
    size,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: AccordionGroupProps & { group: boolean } = $props();

  const current = controllable<string | readonly string[]>(
    () => value,
    (next) => {
      value = next;
    },
    () => defaultValue ?? "",
    (next) => onValueChange?.(next as string | string[]),
  );
  const open = $derived(accordionValues(current.current));

  accordionContext.set({
    get open() {
      return open;
    },
    get highlight() {
      return group ? (highlight ?? "item") : undefined;
    },
    toggle(item) {
      const next = accordionToggle(open, item, { type, collapsible });
      if (next) current.current = accordionEmit(next, type);
    },
  });

  const root = behavior(accordionBehavior, () => ({ group }));
  const attrs = $derived(accordionAttrs({ group, size }));
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach root}>
  {#if group}
    <div data-part="highlight" aria-hidden="true"></div>
    <div data-part="focus-ring" aria-hidden="true"></div>
  {/if}
  {@render children?.()}
</div>
