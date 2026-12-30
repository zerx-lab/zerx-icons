<script lang="ts">
  import { createDropdownMenu } from "@zerx-ui/core/dropdown";
  import { controllable } from "./adapter.svelte";
  import { menuOwnerContext } from "./context";
  import type { DropdownMenuProps } from "./dropdown";

  let {
    open = $bindable(),
    defaultOpen = false,
    onOpenChange,
    disabled = false,
    size,
    children,
  }: DropdownMenuProps = $props();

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
    menu: createDropdownMenu(),
    id: `zx-${uid}`,
    get open() {
      return value.current;
    },
    get disabled() {
      return disabled;
    },
    get size() {
      return size;
    },
    setOpen: (next) => {
      value.current = next;
    },
  });
</script>

{@render children?.()}
