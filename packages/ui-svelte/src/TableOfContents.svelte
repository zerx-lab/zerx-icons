<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/table-of-contents.css";
  import { tocAttrs, tocBehavior, tocLinkAttrs } from "@zerx-ui/core/table-of-contents";
  import { behavior, mergeProps } from "./adapter.svelte";
  import type { TableOfContentsProps } from "./table-of-contents";
  import Tooltip from "./Tooltip.svelte";

  let {
    items,
    side = "left",
    activeId,
    onActiveChange,
    label,
    class: className,
    ref = $bindable(),
    ...rest
  }: TableOfContentsProps = $props();

  let cut = $state<string | null>(null);
  const toc = behavior(tocBehavior, () => ({
    // 复制一份:原地增删条目时行为也能比出变化。
    items: items.map((item) => ({ ...item })),
    side,
    activeId,
    onActiveChange,
    onCutChange: (id: string | null) => {
      cut = id;
    },
  }));
  const attrs = $derived(tocAttrs({ label, side }));
</script>

{#if items.length > 0}
  <nav bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach toc}>
    <div data-part="panel">
      <div data-part="surface" aria-hidden="true"></div>
      <div data-part="viewport">
        <div data-part="list">
          <div data-part="highlight" aria-hidden="true"></div>
          <ul>
            {#each items as item (item.id)}
              <li>
                {#snippet text()}{#if typeof item.label === "string"}{item.label}{:else}{@render item.label()}{/if}{/snippet}
                <Tooltip
                  content={item.label}
                  side={side === "left" ? "right" : "left"}
                  hoverable={false}
                  open={cut === item.id ? undefined : false}
                >
                  {#snippet child(tip)}
                    <a href={`#${item.id}`} {...mergeProps(tip, { ...tocLinkAttrs({ id: item.id, level: item.level }) })}>
                      <span data-part="bar" aria-hidden="true"></span>
                      <span data-part="label">
                        <span aria-hidden="true">{@render text()}</span>
                        <span>{@render text()}</span>
                      </span>
                    </a>
                  {/snippet}
                </Tooltip>
              </li>
            {/each}
          </ul>
        </div>
      </div>
    </div>
  </nav>
{/if}
