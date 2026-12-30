<script lang="ts">
  import { COMMAND_MENU_DIALOG, commandMenuShortcutBehavior } from "@zerx-ui/core/command-menu";
  import { DIALOG_SR_ONLY } from "@zerx-ui/core/dialog";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/command-menu.css";
  import { behavior, controllable, portalTarget, setPortalTarget } from "./adapter.svelte";
  import type { CommandMenuDialogProps } from "./command-menu";
  import { commandDialogContext } from "./context";
  import Dialog from "./Dialog.svelte";
  import DialogContent from "./DialogContent.svelte";
  import DialogDescription from "./DialogDescription.svelte";
  import DialogTitle from "./DialogTitle.svelte";

  let {
    open = $bindable(),
    defaultOpen = false,
    onOpenChange,
    shortcut = "mod+k",
    shortcutScope,
    title = "Command menu",
    description = "Search for a command to run.",
    modal = true,
    container,
    children,
  }: CommandMenuDialogProps = $props();

  const value = controllable(
    () => open,
    (next) => {
      open = next;
    },
    () => defaultOpen,
    (next) => onOpenChange?.(next),
  );
  const setOpen = (next: boolean) => {
    value.current = next;
  };

  const outer = portalTarget();
  setPortalTarget(() => container ?? outer());
  commandDialogContext.set(() => setOpen(false));

  const binding = behavior(commandMenuShortcutBehavior, () => ({
    shortcut,
    open: value.current,
    onOpenChange: setOpen,
    scope: shortcutScope,
  }));
</script>

<span hidden {@attach binding}></span>
<Dialog bind:open={() => value.current, setOpen} {modal}>
  <DialogContent size="lg" showCloseButton={false} class={COMMAND_MENU_DIALOG}>
    <DialogTitle class={DIALOG_SR_ONLY}>{title}</DialogTitle>
    <DialogDescription class={DIALOG_SR_ONLY}>{description}</DialogDescription>
    {@render children?.()}
  </DialogContent>
</Dialog>
