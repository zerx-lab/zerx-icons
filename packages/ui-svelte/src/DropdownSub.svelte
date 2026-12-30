<script lang="ts">
  import { createDropdownMenu } from "@zerx-ui/core/dropdown";
  import { controllable } from "./adapter.svelte";
  import { menuOwnerContext, menuPanelContext } from "./context";
  import type { DropdownSubProps } from "./dropdown";

  let { open = $bindable(), defaultOpen = false, onOpenChange, children }: DropdownSubProps = $props();

  const panel = menuPanelContext.require("DropdownSub");
  const uid = $props.id();
  const value = controllable(
    () => open,
    (next) => {
      open = next;
    },
    () => defaultOpen,
    (next) => onOpenChange?.(next),
  );

  menuOwnerContext.set({
    menu: createDropdownMenu(panel.menu),
    id: `zx-${uid}`,
    get open() {
      return value.current;
    },
    disabled: false,
    get size() {
      return panel.size;
    },
    setOpen: (next) => {
      value.current = next;
    },
  });
</script>

{@render children?.()}
