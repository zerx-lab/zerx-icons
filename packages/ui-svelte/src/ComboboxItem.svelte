<script lang="ts">
  import { comboboxPick } from "@zerx-ui/core/combobox";
  import { menuItemBehavior, menuOptionAttrs } from "@zerx-ui/core/menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/combobox.css";
  import { behavior } from "./adapter.svelte";
  import type { ComboboxItemProps } from "./combobox";
  import { comboboxContext } from "./context";
  import MenuCheck from "./MenuCheck.svelte";

  let { value, icon, disabled, children, ref = $bindable(), ...rest }: ComboboxItemProps = $props();

  const combobox = comboboxContext.require("ComboboxItem");
  const uid = $props.id();
  const itemId = `zx-${uid}`;
  const label = $derived(combobox.items.find((item) => item.value === value)?.label ?? value);
  const item = behavior(menuItemBehavior, () => ({
    onSelect: () => {
      const next = comboboxPick(value, combobox.selected, combobox.multiple, combobox.query);
      combobox.setSelected(next.selected);
      if (!next.open) combobox.setOpen(false);
      if (next.reset) {
        combobox.setDraft(null);
        combobox.setQuery("");
      }
    },
  }));
  const attrs = $derived(
    menuOptionAttrs({
      id: itemId,
      value,
      label,
      disabled,
      selected: combobox.selected.includes(value),
      keepOpen: true,
    }),
  );
</script>

<div bind:this={ref} {...rest} {...attrs} {@attach item}>
  {#if icon}<span data-part="icon" aria-hidden="true">{@render icon()}</span>{/if}
  <span data-part="text">{#if children}{@render children()}{:else}{label}{/if}</span>
  <MenuCheck />
</div>
