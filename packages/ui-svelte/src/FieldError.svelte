<script lang="ts">
  import {
    fieldErrorAttrs,
    fieldErrorIconAttrs,
    fieldErrorListAttrs,
    fieldErrorMessages,
    fieldErrorTextAttrs,
  } from "@zerx-ui/core/field";
  import { circleAlert } from "@zerx-ui/core/glyphs";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/field.css";
  import type { FieldErrorProps } from "./field";
  import Icon from "./Icon.svelte";

  let { children, errors, id, class: className, ref = $bindable(), ...rest }: FieldErrorProps = $props();

  const uid = $props.id();
  const messages = $derived(children ? [] : fieldErrorMessages(errors));
  const attrs = $derived(fieldErrorAttrs({ id: id ?? `zx-${uid}-error` }));
</script>

{#if children || messages.length}
  <div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>
    <Icon glyph={circleAlert} strokeWidth={2} {...fieldErrorIconAttrs()} />
    <div {...fieldErrorTextAttrs()}>
      {#if children}
        {@render children()}
      {:else if messages.length === 1}
        {messages[0]}
      {:else}
        <ul {...fieldErrorListAttrs()}>
          {#each messages as message (message)}<li>{message}</li>{/each}
        </ul>
      {/if}
    </div>
  </div>
{/if}
