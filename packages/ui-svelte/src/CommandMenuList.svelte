<script lang="ts">
  import { commandMenuGroupAttrs, commandMenuHeadingAttrs, commandMenuListAttrs } from "@zerx-ui/core/command-menu";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/command-menu.css";
  import type { CommandMenuListProps } from "./command-menu";
  import CommandMenuItem from "./CommandMenuItem.svelte";
  import { commandMenuContext } from "./context";

  let { renderItem, children, ref = $bindable(), ...rest }: CommandMenuListProps = $props();

  const menu = commandMenuContext.require("CommandMenuList");
</script>

<div data-part="frame">
  <div data-part="viewport">
    <div bind:this={ref} {...rest} {...commandMenuListAttrs(menu.id)}>
      <div data-part="highlight" aria-hidden="true"></div>
      {#each menu.sections as section, index (section.heading ?? "")}
        <div {...commandMenuGroupAttrs(menu.id, index, section.heading !== undefined)}>
          {#if section.heading !== undefined}<div {...commandMenuHeadingAttrs(menu.id, index)}>{section.heading}</div>{/if}
          {#each section.items as item (item.value)}
            {#if renderItem}
              {@render renderItem(item)}
            {:else}
              <CommandMenuItem
                value={item.value}
                label={item.label}
                description={item.description}
                icon={item.icon}
                shortcut={item.shortcut}
                disabled={item.disabled}
                destructive={item.destructive}
              />
            {/if}
          {/each}
        </div>
      {/each}
      {@render children?.()}
    </div>
  </div>
  <div data-part="scrollbar" aria-hidden="true"><div data-part="thumb"></div></div>
</div>
