<script lang="ts">
  import { commandMenuEmptyAttrs } from "@zerx-ui/core/command-menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/command-menu.css";
  import type { CommandMenuEmptyProps } from "./command-menu";
  import { commandMenuContext } from "./context";

  let { children, ref = $bindable(), ...rest }: CommandMenuEmptyProps = $props();

  const menu = commandMenuContext.require("CommandMenuEmpty");
</script>

<!-- 写在一行:样式靠 `:empty` 判断有没有内容,不能混进空白。 -->
<div bind:this={ref} {...rest} {...commandMenuEmptyAttrs()}>{#if menu.sections.length === 0}{@render children?.()}{/if}</div>
