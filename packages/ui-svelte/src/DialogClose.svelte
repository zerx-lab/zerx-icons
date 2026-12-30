<script lang="ts">
  import { dialogCloseAttrs } from "@zerx-ui/core/dialog";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dialog.css";
  import type { Attachment } from "svelte/attachments";
  import { on } from "svelte/events";
  import { attachmentProps, mergeProps } from "./adapter.svelte";
  import { dialogContext } from "./context";
  import type { DialogCloseProps } from "./dialog";

  let { child, children, class: className, ref = $bindable(), ...rest }: DialogCloseProps = $props();

  const dialog = dialogContext.require("DialogClose");

  // 用 `on` 绑定:子元素的处理函数先跑,它 `preventDefault` 了就不关。
  const close: Attachment<HTMLElement> = (node) =>
    on(node, "click", (event) => {
      if (!event.defaultPrevented) dialog.setOpen(false);
    });
  const attached = attachmentProps(close);

  const attrs = $derived(dialogCloseAttrs({ asChild: !!child }));
</script>

{#if child}
  {@render child(mergeProps({ ...rest, class: className }, { ...attrs }, attached))}
{:else}
  <button bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach close}>{@render children?.()}</button>
{/if}
