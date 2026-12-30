<script lang="ts">
  import { dialogTriggerAttrs } from "@zerx-ui/core/dialog";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/dialog.css";
  import type { Attachment } from "svelte/attachments";
  import { on } from "svelte/events";
  import { attachmentProps, mergeProps } from "./adapter.svelte";
  import { dialogContext } from "./context";
  import type { DialogTriggerProps } from "./dialog";

  let { child, children, class: className, ref = $bindable(), ...rest }: DialogTriggerProps = $props();

  const dialog = dialogContext.require("DialogTrigger");

  // 用 `on` 绑定:排在元素自己写的 `onclick` 之后,子元素覆盖了同名属性也不会丢掉打开。
  const open: Attachment<HTMLElement> = (node) =>
    on(node, "click", (event) => {
      if (!event.defaultPrevented) dialog.setOpen(true);
    });
  const attached = attachmentProps(open);

  const attrs = $derived(dialogTriggerAttrs({ asChild: !!child, open: dialog.open, ids: dialog.ids }));
</script>

{#if child}
  {@render child(mergeProps({ ...rest, class: className }, { ...attrs }, attached))}
{:else}
  <button bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach open}>{@render children?.()}</button>
{/if}
