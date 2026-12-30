<script lang="ts">
  import {
    CODE_CHECK_PATH,
    CODE_COPY_IDLE,
    CODE_CROSS_PATHS,
    CODE_RESULT_VIEWBOX,
    codeBlockAttrs,
    codeBlockBehavior,
    codeBlockLines,
    codeBodyAttrs,
    codeCopyTooltip,
    type CodeToken,
  } from "@zerx-ui/core/code-block";
  import { copy } from "@zerx-ui/core/glyphs";
  import * as swap from "@zerx-ui/core/primitives/swap";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/code-block.css";
  import { behavior } from "./adapter.svelte";
  import Button from "./Button.svelte";
  import type { CodeBlockProps } from "./code-block";
  import Icon from "./Icon.svelte";
  import Tooltip from "./Tooltip.svelte";

  let {
    code,
    language,
    title,
    highlight,
    children,
    lineNumbers,
    wrap,
    maxHeight,
    hideHeader,
    onCopy,
    size,
    class: className,
    ref = $bindable(),
    ...rest
  }: CodeBlockProps = $props();

  let copyState = $state.raw(CODE_COPY_IDLE);

  const copying = behavior(codeBlockBehavior, () => ({
    code,
    onCopy,
    onCopyStateChange: (next) => {
      copyState = next;
    },
  }));
  const swapping = behavior(swap.behavior, () => ({}));
  const lines = $derived(children ? null : codeBlockLines({ code, language, highlight, lineNumbers }));
  const attrs = $derived(codeBlockAttrs({ size, wrap, hideHeader, lineNumbers: lineNumbers && !children }));
</script>

{#snippet tokens(line: readonly CodeToken[])}{#each line as token, index (index)}{#if token.type === "plain"}{token.text}{:else}<span data-token={token.type}>{token.text}</span>{/if}{/each}{/snippet}

{#snippet copyButton()}
  <Tooltip content={codeCopyTooltip(copyState)} open={copyState.result && copyState.engaged ? true : undefined}>
    {#snippet child(props)}
      <Button {...props} variant="ghost" size="icon-compact" label="Copy code" data-part="copy">
        <span class="zx-swap" data-part="copy-icon" {@attach swapping}>
          <span data-part="swap-item" data-active={copyState.result ? undefined : ""}>
            <Icon glyph={copy} />
          </span>
          <span data-part="swap-item" data-result="copied" data-active={copyState.result === "copied" ? "" : undefined}>
            <svg viewBox={CODE_RESULT_VIEWBOX} aria-hidden="true">
              <path d={CODE_CHECK_PATH} pathLength="1" />
            </svg>
          </span>
          <span data-part="swap-item" data-result="failed" data-active={copyState.result === "failed" ? "" : undefined}>
            <svg viewBox={CODE_RESULT_VIEWBOX} aria-hidden="true">
              {#each CODE_CROSS_PATHS as path (path)}
                <path d={path} pathLength="1" />
              {/each}
            </svg>
          </span>
        </span>
      </Button>
    {/snippet}
  </Tooltip>
  <span data-part="sr" role="status" aria-live="polite"></span>
{/snippet}

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach copying}>
  {#if hideHeader}
    {@render copyButton()}
  {:else}
    <div data-part="header">
      <span data-part="title" dir="auto">
        {#if title && typeof title !== "string"}{@render title()}{:else}{title || language}{/if}
      </span>
      {@render copyButton()}
    </div>
  {/if}
  <div {...codeBodyAttrs({ maxHeight })} style={maxHeight === undefined ? undefined : `max-height: ${maxHeight}px`}>
    {#if lines}
      <pre data-part="pre"><code data-part="code">{#if lineNumbers}{#each lines.rows as line, index (index)}<span data-part="line"><span data-part="number" aria-hidden="true" style="width: {lines.digits}ch">{index + 1}</span><span data-part="text">{@render tokens(line)}</span></span>{/each}{:else}{@render tokens(lines.rows[0] ?? [])}{/if}</code></pre>
    {:else}
      {@render children?.()}
    {/if}
  </div>
</div>
