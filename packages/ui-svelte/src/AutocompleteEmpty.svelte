<script lang="ts">
  import { menuEmptyAttrs } from "@zerx-ui/core/menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/autocomplete.css";
  import type { AutocompleteEmptyProps } from "./autocomplete";
  import { autocompleteContext } from "./context";
  import { heldWhileClosed } from "./menu.svelte";

  let { children, ref = $bindable(), ...rest }: AutocompleteEmptyProps = $props();

  const autocomplete = autocompleteContext.require("AutocompleteEmpty");
  const empty = heldWhileClosed(
    () => autocomplete.empty,
    () => autocomplete.shown,
  );
</script>

<!-- 写在一行:样式靠 `:empty` 判断有没有内容,不能混进空白。 -->
<div bind:this={ref} {...rest} {...menuEmptyAttrs()}>{#if empty.current}{@render children?.()}{/if}</div>
