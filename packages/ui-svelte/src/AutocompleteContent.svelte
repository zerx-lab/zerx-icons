<script lang="ts">
  import { autocompleteContentAttrs } from "@zerx-ui/core/autocomplete";
  import { comboboxContentBehavior } from "@zerx-ui/core/combobox";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/autocomplete.css";
  import type { AutocompleteContentProps } from "./autocomplete";
  import { autocompleteContext } from "./context";
  import MenuPopup from "./MenuPopup.svelte";

  let {
    side,
    align,
    sideOffset,
    collisionBoundary,
    collisionPadding,
    avoidCollisions,
    children,
    ref = $bindable(),
    ...rest
  }: AutocompleteContentProps = $props();

  const autocomplete = autocompleteContext.require("AutocompleteContent");
  const popupBehavior = comboboxContentBehavior(autocomplete.controller);
</script>

<MenuPopup
  bind:ref
  {...rest}
  id={autocomplete.id}
  size={autocomplete.size}
  popupAttrs={autocompleteContentAttrs}
  {popupBehavior}
  options={{
    menu: autocomplete.controller.menu,
    open: autocomplete.shown,
    onOpenChange: autocomplete.setOpen,
    side,
    align,
    sideOffset,
    collisionBoundary,
    collisionPadding,
    avoidCollisions,
  }}
  {children}
/>
