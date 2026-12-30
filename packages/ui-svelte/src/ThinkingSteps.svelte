<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/thinking-steps.css";
  import { thinkingStepsAttrs, thinkingStepsOpen } from "@zerx-ui/core/thinking-steps";
  import { controllable } from "./adapter.svelte";
  import { thinkingStepsContext } from "./context";
  import type { ThinkingStepsProps } from "./thinking-steps";

  let {
    open = $bindable(),
    defaultOpen,
    onOpenChange,
    running,
    size,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: ThinkingStepsProps = $props();

  const uid = $props.id();
  const panelId = `zx-${uid}`;
  // 读者开合过之后以 `open` 里写回的结果为准,之前跟随 `running` 与 `defaultOpen`。
  const shown = controllable<boolean>(
    () => open,
    (next) => (open = next),
    () => thinkingStepsOpen({ running, defaultOpen }),
    (next) => onOpenChange?.(next),
  );
  const attrs = $derived(thinkingStepsAttrs({ size }));

  thinkingStepsContext.set({
    get open() {
      return shown.current;
    },
    get running() {
      return running === true;
    },
    panelId,
    toggle: () => {
      shown.current = !shown.current;
    },
  });
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>{@render children?.()}</div>
