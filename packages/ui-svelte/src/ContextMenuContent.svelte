<script lang="ts">
  import { contextMenuContentAttrs, contextMenuPopupOptions } from "@zerx-ui/core/context-menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/context-menu.css";
  import { contextMenuContext, menuOwnerContext } from "./context";
  import type { ContextMenuContentProps } from "./context-menu";
  import MenuPopup from "./MenuPopup.svelte";

  let {
    multiple,
    sideOffset,
    width = 288,
    collisionPadding = 0,
    children,
    ref = $bindable(),
    ...rest
  }: ContextMenuContentProps = $props();

  const owner = menuOwnerContext.require("ContextMenuContent");
  const context = contextMenuContext.require("ContextMenuContent");
  const anchored = contextMenuPopupOptions(context);
</script>

<MenuPopup
  bind:ref
  {...rest}
  id={owner.id}
  size={owner.size}
  popupAttrs={contextMenuContentAttrs}
  options={{
    ...anchored,
    menu: context.menu,
    open: owner.open,
    onOpenChange: owner.setOpen,
    sideOffset: sideOffset ?? anchored.sideOffset,
    multiple,
    width,
    collisionPadding,
  }}
  {children}
/>
