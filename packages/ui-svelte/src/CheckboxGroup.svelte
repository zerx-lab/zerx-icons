<script lang="ts">
  import { checkboxGroupAttrs, checkboxGroupBehavior } from "@zerx-ui/core/checkbox-group";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/checkbox-group.css";
  import { behavior, controllable, mergeProps } from "./adapter.svelte";
  import type { CheckboxGroupProps } from "./checkbox-group";
  import { checkboxGroupContext } from "./context";

  let {
    value = $bindable(),
    defaultValue = [],
    onValueChange,
    size,
    ariaLabel,
    children,
    class: className,
    ref = $bindable(),
    ...rest
  }: CheckboxGroupProps = $props();

  const selected = controllable(
    () => value,
    (next) => {
      value = next;
    },
    () => defaultValue,
    (next) => onValueChange?.(next),
  );

  checkboxGroupContext.set({
    get value() {
      return selected.current;
    },
  });

  const group = behavior(checkboxGroupBehavior, () => ({
    value: selected.current,
    onValueChange: (next: string[]) => {
      selected.current = next;
    },
  }));
  const attrs = $derived(checkboxGroupAttrs({ size, ariaLabel }));
</script>

<div bind:this={ref} {...mergeProps(rest, { ...attrs })} class={[attrs.class, className]} {@attach group}>
  <div data-part="merge-layer" aria-hidden="true"></div>
  <div data-part="highlight" aria-hidden="true"></div>
  {@render children?.()}
  <div data-part="focus-ring" aria-hidden="true"></div>
</div>
