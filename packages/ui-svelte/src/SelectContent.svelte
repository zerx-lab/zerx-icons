<script lang="ts">
  import { selectContentAttrs, selectContentBehavior } from "@zerx-ui/core/select";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/select.css";
  import { menuOwnerContext } from "./context";
  import MenuPopup from "./MenuPopup.svelte";
  import type { SelectContentProps } from "./select";
  import SelectItems from "./SelectItems.svelte";

  let { children, ref = $bindable(), ...rest }: SelectContentProps = $props();

  const owner = menuOwnerContext.require("SelectContent");
</script>

<SelectItems {children} />
<MenuPopup
  bind:ref
  {...rest}
  id={owner.id}
  size={owner.size}
  popupAttrs={selectContentAttrs}
  popupBehavior={selectContentBehavior}
  focusRing
  options={{ menu: owner.menu, open: owner.open, onOpenChange: owner.setOpen }}
  {children}
/>
