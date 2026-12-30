<script lang="ts">
  import { menuEmptyAttrs } from "@zerx-ui/core/menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/combobox.css";
  import type { ComboboxEmptyProps } from "./combobox";
  import { comboboxRowsContext } from "./context";

  let { children, allSelected, ref = $bindable(), ...rest }: ComboboxEmptyProps = $props();

  const rows = comboboxRowsContext.require("ComboboxEmpty");
</script>

<!-- 写在一行:样式靠 `:empty` 判断有没有内容,不能混进空白。 -->
<div bind:this={ref} {...rest} {...menuEmptyAttrs()}>{#if rows.current.empty}{#if rows.current.allSelected && allSelected !== undefined}{#if typeof allSelected === "string"}{allSelected}{:else}{@render allSelected()}{/if}{:else}{@render children?.()}{/if}{/if}</div>
