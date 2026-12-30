<!--
  弹层(根菜单与子菜单)的标记,dropdown 与其余菜单类组件共用。
  `options` 原样交给 core 的弹层行为;其余属性写在面板上。向后代提供面板与表面层级的上下文。
  select 等用 `popupAttrs` 换角色与类名,用 `popupBehavior`(只读一次)换行为。
-->
<script lang="ts">
  import type { Attrs } from "@zerx-ui/core/attrs";
  import type { BehaviorFactory } from "@zerx-ui/core/behavior";
  import {
    menuPopupAttrs,
    menuPopupBehavior,
    menuPositionerAttrs,
    menuShieldAttrs,
    menuSurface,
    type MenuPopupAttrsOptions,
    type MenuPopupOptions,
    type MenuSize,
  } from "@zerx-ui/core/menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/menu.css";
  import { untrack } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import { behavior, createHeld } from "./adapter.svelte";
  import { menuPanelContext, surfaceContext } from "./context";
  import Portal from "./Portal.svelte";

  let {
    id,
    size,
    options,
    popupAttrs = menuPopupAttrs,
    popupBehavior = menuPopupBehavior,
    focusRing = false,
    children,
    class: className,
    ref = $bindable(),
    ...rest
  }: HTMLAttributes<HTMLDivElement> & {
    id: string;
    size?: MenuSize | undefined;
    options: Omit<MenuPopupOptions, "onExitComplete">;
    popupAttrs?: (options: MenuPopupAttrsOptions) => Attrs;
    popupBehavior?: BehaviorFactory<HTMLElement, MenuPopupOptions>;
    /** 渲染在行间移动的焦点环。 */
    focusRing?: boolean;
    ref?: HTMLDivElement | null;
  } = $props();

  const substrate = surfaceContext.get();
  surfaceContext.set(() => menuSurface(substrate?.()));
  menuPanelContext.set({
    get menu() {
      return options.menu;
    },
    get multiple() {
      return !!options.multiple;
    },
    get size() {
      return size;
    },
    get open() {
      return options.open;
    },
  });

  const sub = $derived(options.menu.parent !== null);
  const held = createHeld(() => options.open);
  const popup = behavior(
    untrack(() => popupBehavior),
    () => ({ ...options, onExitComplete: held.release }),
  );
  const attrs = $derived(popupAttrs({ id, sub, size, substrate: substrate?.() }));
</script>

{#if held.mounted}
  <Portal>
    <!-- 子菜单没有遮挡层;遮挡层必须紧挨在定位层前面。 -->
    {#if !sub}<div {...menuShieldAttrs()}></div>{/if}
    <div {...menuPositionerAttrs({ sub })} {@attach popup}>
      <div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>
        <div data-part="viewport">
          <div data-part="list">
            {#if options.multiple}
              <div data-part="merge-layer" aria-hidden="true"></div>
            {:else}
              <div data-part="indicator" aria-hidden="true"></div>
            {/if}
            <div data-part="highlight" aria-hidden="true"></div>
            {#if focusRing}<div data-part="focus-ring" aria-hidden="true"></div>{/if}
            {@render children?.()}
          </div>
        </div>
        <div data-part="scrollbar" aria-hidden="true"><div data-part="thumb"></div></div>
      </div>
    </div>
  </Portal>
{/if}
