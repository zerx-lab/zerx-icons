<script lang="ts">
  import { comboboxContentAttrs, comboboxContentBehavior, comboboxRows } from "@zerx-ui/core/combobox";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/combobox.css";
  import type { ComboboxContentProps } from "./combobox";
  import { comboboxContext, comboboxRowsContext } from "./context";
  import { heldWhileClosed } from "./menu.svelte";
  import MenuPopup from "./MenuPopup.svelte";

  let {
    side,
    align,
    sideOffset,
    collisionBoundary,
    collisionPadding,
    children,
    ref = $bindable(),
    ...rest
  }: ComboboxContentProps = $props();

  const combobox = comboboxContext.require("ComboboxContent");
  const rows = heldWhileClosed(
    () =>
      comboboxRows({
        items: combobox.items,
        selected: combobox.selected,
        multiple: combobox.multiple,
        query: combobox.query,
        filter: combobox.filter,
        hideSelected: combobox.hideSelected,
        creatable: combobox.onCreate !== undefined,
      }),
    () => combobox.open,
  );
  comboboxRowsContext.set(rows);
  const popupBehavior = comboboxContentBehavior(combobox.controller);
</script>

<MenuPopup
  bind:ref
  {...rest}
  id={combobox.id}
  size={combobox.size}
  popupAttrs={comboboxContentAttrs}
  {popupBehavior}
  options={{
    menu: combobox.controller.menu,
    open: combobox.open,
    onOpenChange: combobox.setOpen,
    side,
    align,
    sideOffset,
    collisionBoundary,
    collisionPadding,
    multiple: combobox.multiple,
  }}
  {children}
/>
