<script lang="ts">
  import { contextMenuTriggerAttrs, contextMenuTriggerBehavior } from "@zerx-ui/core/context-menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/context-menu.css";
  import { attachmentProps, behavior, mergeProps } from "./adapter.svelte";
  import { contextMenuContext, menuOwnerContext } from "./context";
  import type { ContextMenuTriggerProps } from "./context-menu";

  let {
    child,
    onOpen,
    filter,
    disabled,
    children,
    class: className,
    ref = $bindable(),
    ...rest
  }: ContextMenuTriggerProps = $props();

  const owner = menuOwnerContext.require("ContextMenuTrigger");
  const context = contextMenuContext.require("ContextMenuTrigger");
  const trigger = behavior(contextMenuTriggerBehavior, () => ({
    context,
    open: owner.open,
    disabled: owner.disabled || disabled === true,
    filter,
    onOpen,
    onOpenChange: owner.setOpen,
  }));
  const attached = attachmentProps(trigger);
  const attrs = $derived(contextMenuTriggerAttrs({ asChild: !!child }));
</script>

{#if child}
  {@render child(mergeProps(rest, { class: className }, attached))}
{:else}
  <div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach trigger}>
    {@render children?.()}
  </div>
{/if}
