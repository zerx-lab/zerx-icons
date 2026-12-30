<script lang="ts">
  import { createContextMenu } from "@zerx-ui/core/context-menu";
  import { contextMenuContext, menuOwnerContext } from "./context";
  import type { ContextMenuProps } from "./context-menu";

  let { onOpenChange, disabled = false, size, children }: ContextMenuProps = $props();

  const uid = $props.id();
  let open = $state(false);
  const context = createContextMenu();
  contextMenuContext.set(context);
  menuOwnerContext.set({
    menu: context.menu,
    id: `zx-${uid}`,
    get open() {
      return open;
    },
    get disabled() {
      return disabled;
    },
    get size() {
      return size;
    },
    setOpen: (next) => {
      if (next === open) return;
      open = next;
      onOpenChange?.(next);
    },
  });
</script>

{@render children?.()}
