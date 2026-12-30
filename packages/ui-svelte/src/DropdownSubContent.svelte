<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dropdown.css";
  import { menuOwnerContext } from "./context";
  import type { DropdownSubContentProps } from "./dropdown";
  import MenuPopup from "./MenuPopup.svelte";

  let {
    multiple = false,
    sideOffset,
    alignOffset,
    width,
    ref = $bindable(),
    ...rest
  }: DropdownSubContentProps = $props();

  const owner = menuOwnerContext.require("DropdownSubContent");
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
    sideOffset,
    alignOffset,
    width,
  }}
/>
