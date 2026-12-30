<!-- DatePicker 与 ColorPickerPopover 共用的弹层标记;行为在 core 的 `popover.ts`。 -->
<script lang="ts">
  import {
    popoverBehavior,
    popoverPanelAttrs,
    popoverPositionerAttrs,
    popoverShieldAttrs,
    type PopoverOptions,
    type PopoverPanelAttrsOptions,
  } from "@zerx-ui/core/popover";
  import "@zerx-ui/core/styles/popover.css";
  import type { Snippet } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import { behavior, createHeld } from "./adapter.svelte";
  import { surfaceContext } from "./context";
  import Portal from "./Portal.svelte";

  let {
    panel,
    shield = false,
    panelRef = $bindable(),
    children,
    ...options
  }: Omit<PopoverOptions, "onExitComplete"> & {
    panel: Omit<PopoverPanelAttrsOptions, "substrate">;
    /** 是否铺透明遮挡层。 */
    shield?: boolean;
    panelRef?: HTMLDivElement | null;
    children: Snippet;
  } = $props();

  const substrate = surfaceContext.get();
  surfaceContext.set(() => Math.min((substrate?.() ?? 1) + 2, 8));

  // 打开时挂进 portal,关闭后留到退场播完。
  const held = createHeld(() => options.open);
  const layering = behavior(popoverBehavior, () => ({ ...options, onExitComplete: held.release }));
  // 面板节点要在行为建立之前交出去:`initialFocus` 建层时就读它。
  const attach: Attachment<HTMLElement> = (node) => {
    panelRef = node.firstElementChild as HTMLDivElement;
    const detach = layering(node);
    return () => {
      detach?.();
      panelRef = null;
    };
  };
</script>

{#if held.mounted}
  <Portal>
    {#if shield}<div {...popoverShieldAttrs()}></div>{/if}
    <div {...popoverPositionerAttrs()} {@attach attach}>
      <div {...popoverPanelAttrs({ ...panel, substrate: substrate?.() })}>
        {@render children()}
      </div>
    </div>
  </Portal>
{/if}
