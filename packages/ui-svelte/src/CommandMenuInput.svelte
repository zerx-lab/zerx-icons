<script lang="ts">
  import {
    commandMenuInputAttrs,
    commandMenuInputRowAttrs,
    commandMenuPlaceholder,
  } from "@zerx-ui/core/command-menu";
  import { search } from "@zerx-ui/core/glyphs";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/command-menu.css";
  import type { CommandMenuInputProps } from "./command-menu";
  import { commandMenuContext } from "./context";
  import Icon from "./Icon.svelte";

  let { placeholder = commandMenuPlaceholder, icon, ref = $bindable(), ...rest }: CommandMenuInputProps = $props();

  const menu = commandMenuContext.require("CommandMenuInput");
</script>

<div {...commandMenuInputRowAttrs()}>
  {#if icon !== null}
    <span data-part="icon" aria-hidden="true"
      >{#if icon}{@render icon()}{:else}<Icon glyph={search} />{/if}</span
    >
  {/if}
  <input
    bind:this={ref}
    autocomplete="off"
    autocorrect="off"
    autocapitalize="off"
    spellcheck="false"
    {...rest}
    {...commandMenuInputAttrs({ id: menu.id, autoFocus: menu.inDialog })}
    type="text"
    {placeholder}
    value={menu.text}
  />
</div>
