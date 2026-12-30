<script lang="ts">
  import {
    askFieldAttrs,
    askFreeAttrs,
    askOtherAttrs,
    askRowAttrs,
    askRowsAttrs,
    type AskView,
  } from "@zerx-ui/core/ask-user-questions";
  import { arrowRight } from "@zerx-ui/core/glyphs";
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  let { view, error, errorId }: { view: AskView; error: string | null; errorId: string } = $props();

  const uid = $props.id();
  const titleId = `zx-${uid}-title`;
  const left = $derived(view.question.chipPosition === "left");
  const single = $derived(view.mode === "single");
</script>

{#snippet arrow()}
  <span data-part="arrow" aria-hidden="true"><Icon glyph={arrowRight} /></span>
{/snippet}

{#snippet chip(index: number)}
  <span data-part="chip" aria-hidden="true">{index + 1}</span>
{/snippet}

{#snippet row(index: number, content: Snippet, control: Snippet)}
  {#if left}
    <span data-part="slot">{@render chip(index)}</span>
    {@render content()}
    {#if single}<span data-part="end">{@render control()}</span>{/if}
  {:else}
    {@render content()}
    <span data-part="slot">
      {@render chip(index)}
      {#if single}{@render control()}{/if}
    </span>
  {/if}
{/snippet}

<div data-part="question">
  <h3 data-part="title" id={titleId}>{view.question.title}</h3>
  {#if view.mode === "text"}
    <div {...askFreeAttrs(view)}>
      <textarea {...askFieldAttrs(view, error ? errorId : null)}></textarea>
    </div>
  {:else}
    <div {...askRowsAttrs(view, titleId)}>
      <div data-part="highlight" aria-hidden="true"></div>
      <div data-part="merge-layer" aria-hidden="true"></div>
      {#each view.options as option, index (option.id ?? index)}
        <div {...askRowAttrs(view, index)}>
          {#snippet content()}
            <span data-part="text">
              <span data-part="label">
                <span aria-hidden="true">{option.title}</span>
                <span>{option.title}</span>
              </span>
              {#if option.description}
                {" "}
                <span data-part="description">{option.description}</span>
              {/if}
            </span>
          {/snippet}
          {@render row(index, content, arrow)}
        </div>
      {/each}
      {#if view.question.allowOther}
        <div {...askOtherAttrs(view)}>
          {#snippet content()}
            <span data-part="text">
              <textarea {...askFieldAttrs(view)}></textarea>
            </span>
          {/snippet}
          {#snippet submit()}
            <button type="button" data-part="arrow" data-submit="" tabindex="-1" aria-label="Submit answer">
              <Icon glyph={arrowRight} />
            </button>
          {/snippet}
          {@render row(view.options.length, content, submit)}
        </div>
      {/if}
      <div data-part="focus-ring" aria-hidden="true"></div>
    </div>
  {/if}
</div>
