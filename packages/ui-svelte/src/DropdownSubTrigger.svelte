<script lang="ts">
  import { dropdownSubTriggerAttrs, dropdownSubTriggerBehavior } from "@zerx-ui/core/dropdown";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dropdown.css";
  import { behavior } from "./adapter.svelte";
  import { menuOwnerContext } from "./context";
  import type { DropdownSubTriggerProps } from "./dropdown";
  import MenuRow from "./MenuRow.svelte";

  let { value, label, disabled, ref = $bindable(), ...rest }: DropdownSubTriggerProps = $props();

  const sub = menuOwnerContext.require("DropdownSubTrigger");
  const trigger = behavior(dropdownSubTriggerBehavior, () => ({
    menu: sub.menu,
    open: sub.open,
    disabled,
    onOpenChange: sub.setOpen,
  }));
  const attrs = $derived(dropdownSubTriggerAttrs({ id: sub.id, open: sub.open, value, label, disabled }));
</script>

<MenuRow bind:ref {...rest} {attrs} attach={trigger} {label} chevron />
