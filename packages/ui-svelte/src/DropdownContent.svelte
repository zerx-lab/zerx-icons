<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dropdown.css";
  import { menuOwnerContext } from "./context";
  import type { DropdownContentProps } from "./dropdown";
  import MenuPopup from "./MenuPopup.svelte";

  let {
    multiple = false,
    side,
    align,
    sideOffset,
    collisionBoundary,
    collisionPadding,
    width,
    ref = $bindable(),
    ...rest
  }: DropdownContentProps = $props();

  const owner = menuOwnerContext.require("DropdownContent");
</script>

<MenuPopup
  bind:ref
  {...rest}
  id={owner.id}
  size={owner.size}
  options={{
    menu: owner.menu,
    open: owner.open,
    onOpenChange: owner.setOpen,
    multiple,
    side,
    align,
    sideOffset,
    collisionBoundary,
    collisionPadding,
    width,
  }}
/>
