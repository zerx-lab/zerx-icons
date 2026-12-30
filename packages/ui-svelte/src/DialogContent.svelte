<script lang="ts">
  import {
    dialogCloseButtonAttrs,
    dialogCloseButtonOptions,
    dialogContentAttrs,
    dialogContentBehavior,
    dialogScrimAttrs,
    dialogSurface,
  } from "@zerx-ui/core/dialog";
  import { close } from "@zerx-ui/core/glyphs";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dialog.css";
  import { behavior, createHeld } from "./adapter.svelte";
  import Button from "./Button.svelte";
  import { dialogContext, surfaceContext } from "./context";
  import type { DialogContentProps } from "./dialog";
  import Icon from "./Icon.svelte";
  import Portal from "./Portal.svelte";

  let {
    size,
    position,
    showCloseButton = true,
    contained = false,
    children,
    class: className,
    ref = $bindable(),
    ...rest
  }: DialogContentProps = $props();

  const dialog = dialogContext.require("DialogContent");
  const substrate = surfaceContext.get();
  surfaceContext.set(() => dialogSurface(substrate?.()));

  const held = createHeld(() => dialog.open);
  const panel = behavior(dialogContentBehavior, () => ({
    open: dialog.open,
    modal: dialog.modal,
    onOpenChange: dialog.setOpen,
    onExitComplete: held.release,
  }));
  const attrs = $derived(
    dialogContentAttrs({ size, position, contained, modal: dialog.modal, ids: dialog.ids, substrate: substrate?.() }),
  );
</script>

{#snippet layer()}
  <div {...dialogScrimAttrs({ contained, modal: dialog.modal })}></div>
  <div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach panel}>
    {@render children?.()}
    {#if showCloseButton}
      <Button {...dialogCloseButtonOptions} {...dialogCloseButtonAttrs()} onclick={() => dialog.setOpen(false)}>
        <Icon glyph={close} />
      </Button>
    {/if}
  </div>
{/snippet}

{#if held.mounted}
  {#if contained}
    {@render layer()}
  {:else}
    <Portal>{@render layer()}</Portal>
  {/if}
{/if}
