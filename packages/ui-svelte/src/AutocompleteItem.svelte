<script lang="ts">
  import { cornerDownLeft } from "@zerx-ui/core/glyphs";
  import { menuItemBehavior, menuOptionAttrs } from "@zerx-ui/core/menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/autocomplete.css";
  import { behavior } from "./adapter.svelte";
  import type { AutocompleteItemProps } from "./autocomplete";
  import AutocompleteMatch from "./AutocompleteMatch.svelte";
  import { autocompleteContext } from "./context";
  import Icon from "./Icon.svelte";

  let { value, icon, disabled, children, ref = $bindable(), ...rest }: AutocompleteItemProps = $props();

  const autocomplete = autocompleteContext.require("AutocompleteItem");
  const uid = $props.id();
  const itemId = `zx-${uid}`;
  const label = $derived(autocomplete.items.find((item) => item.value === value)?.label ?? value);
  const item = behavior(menuItemBehavior, () => ({
    onSelect: () => {
      autocomplete.setDraft(null);
      autocomplete.setValue(label);
      autocomplete.setOpen(false);
    },
  }));
  const attrs = $derived(menuOptionAttrs({ id: itemId, value, label, disabled, keepOpen: true }));
</script>

<div bind:this={ref} {...rest} {...attrs} {@attach item}>
  {#if icon}<span data-part="icon" aria-hidden="true">{@render icon()}</span>{/if}
  <span data-part="text">{#if children}{@render children()}{:else}<AutocompleteMatch text={label} query={autocomplete.value} />{/if}</span>
  <span data-part="enter" aria-hidden="true"><Icon glyph={cornerDownLeft} /></span>
</div>
