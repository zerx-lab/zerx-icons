<script lang="ts">
  import { menuItemAttrs, menuItemBehavior } from "@zerx-ui/core/dropdown";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dropdown.css";
  import { behavior } from "./adapter.svelte";
  import { menuPanelContext } from "./context";
  import type { MenuItemProps } from "./dropdown";
  import MenuRow from "./MenuRow.svelte";

  let {
    value,
    label,
    checked,
    disabled,
    destructive,
    closeOnClick,
    onSelect,
    ref = $bindable(),
    ...rest
  }: MenuItemProps = $props();

  const panel = menuPanelContext.require("MenuItem");
  const item = behavior(menuItemBehavior, () => ({ onSelect }));
  const attrs = $derived(
    menuItemAttrs({ value, label, checked, disabled, destructive, closeOnClick, multiple: panel.multiple }),
  );
</script>

<MenuRow bind:ref {...rest} {attrs} attach={item} {label} {checked} />
