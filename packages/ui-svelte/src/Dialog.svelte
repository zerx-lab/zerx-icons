<script lang="ts">
  import { dialogIds } from "@zerx-ui/core/dialog";
  import { controllable } from "./adapter.svelte";
  import { dialogContext } from "./context";
  import type { DialogProps } from "./dialog";

  let { open = $bindable(), defaultOpen = false, onOpenChange, modal = true, children }: DialogProps = $props();

  const uid = $props.id();
  const value = controllable(
    () => open,
    (next) => {
      open = next;
    },
    () => defaultOpen,
    (next) => onOpenChange?.(next),
  );

  dialogContext.set({
    ids: dialogIds(`zx-${uid}`),
    get open() {
      return value.current;
    },
    get modal() {
      return modal;
    },
    setOpen: (next) => {
      value.current = next;
    },
  });
</script>

{@render children?.()}
