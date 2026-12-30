<!--
  一行的标记,菜单类组件共用。属性函数的结果经 `attrs` 传入,行为经 `attach`。
  `checked` 不传(undefined)就没有勾;传了 `false` 也占位。
-->
<script lang="ts">
  import type { Attrs } from "@zerx-ui/core/attrs";
  import { chevronRight } from "@zerx-ui/core/glyphs";
  import { menuCheckPath } from "@zerx-ui/core/menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/menu.css";
  import type { Snippet } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import type { HTMLAttributes } from "svelte/elements";
  import Icon from "./Icon.svelte";
  import KbdGroup from "./KbdGroup.svelte";

  let {
    attrs,
    attach,
    label,
    icon,
    leading,
    checked,
    shortcut,
    chevron = false,
    class: className,
    ref = $bindable(),
    ...rest
  }: Omit<HTMLAttributes<HTMLDivElement>, "children"> & {
    attrs: Attrs;
    attach: Attachment<HTMLDivElement>;
    label: string;
    icon?: Snippet | undefined;
    leading?: Snippet | undefined;
    checked?: boolean | undefined;
    shortcut?: string | readonly string[] | undefined;
    chevron?: boolean;
    ref?: HTMLDivElement | null;
  } = $props();
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach attach}>
  {#if leading}<span data-part="leading">{@render leading()}</span>{/if}
  {#if icon}<span data-part="icon" aria-hidden="true">{@render icon()}</span>{/if}
  <span data-part="text">
    <span aria-hidden="true">{label}</span>
    <span>{label}</span>
  </span>
  {#if checked !== undefined}
    <span data-part="check" aria-hidden="true">
      <svg
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linecap="round"
        stroke-linejoin="round"
      >
        <path d={menuCheckPath} pathLength="1" />
      </svg>
    </span>
  {/if}
  {#if shortcut}<KbdGroup keys={shortcut} data-part="shortcut" aria-hidden="true" />{/if}
  {#if chevron}<span data-part="chevron" aria-hidden="true"><Icon glyph={chevronRight} /></span>{/if}
</div>
