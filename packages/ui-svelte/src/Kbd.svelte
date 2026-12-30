<script lang="ts">
  import { kbdAttrs } from "@zerx-ui/core/kbd";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/kbd.css";
  import type { Attachment } from "svelte/attachments";
  import type { KbdProps } from "./kbd";

  let { tone, children, class: className, ref = $bindable(), ...rest }: KbdProps = $props();

  let text = $state<string>();

  // 片段的文字在渲染前拿不到,只能挂载后读 DOM 来决定字体。
  const readText: Attachment<HTMLElement> = (node) => {
    const read = () => {
      text = node.textContent?.trim();
    };
    read();
    const observer = new MutationObserver(read);
    observer.observe(node, { childList: true, characterData: true, subtree: true });
    return () => observer.disconnect();
  };

  const attrs = $derived(kbdAttrs({ tone, text }));
</script>

<kbd bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach readText}>{@render children?.()}</kbd>
