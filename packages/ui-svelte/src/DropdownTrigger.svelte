<script lang="ts">
  import { dropdownTriggerAttrs, dropdownTriggerBehavior } from "@zerx-ui/core/dropdown";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dropdown.css";
  import { attachmentProps, behavior, mergeProps } from "./adapter.svelte";
  import { menuOwnerContext } from "./context";
  import type { DropdownTriggerProps } from "./dropdown";

  let { child, disabled = false, openOnHover, delay, closeDelay, ...rest }: DropdownTriggerProps = $props();

  const owner = menuOwnerContext.require("DropdownTrigger");
  const inert = $derived(owner.disabled || disabled);
  const trigger = behavior(dropdownTriggerBehavior, () => ({
    menu: owner.menu,
    open: owner.open,
    disabled: inert,
    openOnHover,
    delay,
    closeDelay,
    onOpenChange: owner.setOpen,
  }));
  const attached = attachmentProps(trigger);
  const attrs = $derived(dropdownTriggerAttrs({ id: owner.id, open: owner.open, disabled: inert, size: owner.size }));
</script>

{@render child(mergeProps(rest, { ...attrs }, attached))}
