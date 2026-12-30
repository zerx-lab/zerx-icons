<script lang="ts">
  import {
    cardAttrs,
    cardDismissAttrs,
    cardOverlayAttrs,
    cardPartAttrs,
    cardState,
    type CardOptions,
  } from "@zerx-ui/core/card";
  import { close } from "@zerx-ui/core/glyphs";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/card.css";
  import type { CardProps } from "./card";
  import { cardGroupContext, cardTitleContext } from "./context";
  import Icon from "./Icon.svelte";

  let {
    onClick,
    onclick,
    onDismiss,
    href,
    external,
    label,
    selected,
    disabled,
    dismissible,
    dismissOnHover,
    size,
    image,
    children,
    class: className,
    ref = $bindable(),
    ...rest
  }: CardProps = $props();

  const group = cardGroupContext.get();
  const uid = $props.id();
  const titleId = `zx-${uid}-title`;
  cardTitleContext.set(titleId);

  const options: CardOptions = $derived({
    href,
    external,
    clickable: !!(onClick || onclick),
    label,
    selected,
    disabled,
    dismissible,
    dismissOnHover,
    size,
    image: !!image,
  });
  const groupOptions = $derived(group?.() ?? null);
  const view = $derived(cardState(options, groupOptions));
  const attrs = $derived(cardAttrs(options, groupOptions));

  function click(event: Parameters<NonNullable<CardProps["onclick"]>>[0]): void {
    onclick?.(event);
    onClick?.();
  }
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>
  {#if selected}<span {...cardPartAttrs("fill")} aria-hidden="true"></span>{/if}
  {#if view.overlay}
    <svelte:element this={view.overlay} {...cardOverlayAttrs(options, titleId)} {...view.native} onclick={click}
    ></svelte:element>
  {/if}
  {@render image?.()}
  {#if image && view.orientation === "inline"}
    <div {...cardPartAttrs("column")}>{@render children?.()}</div>
  {:else}
    {@render children?.()}
  {/if}
  {#if dismissible}
    <button {...cardDismissAttrs()} onclick={() => onDismiss?.()}><Icon glyph={close} /></button>
  {/if}
</div>
