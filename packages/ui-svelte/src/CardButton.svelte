<script lang="ts">
  import {
    cardButtonAttrs,
    cardButtonBehavior,
    cardButtonState,
    type CardButtonOptions,
  } from "@zerx-ui/core/card";
  import { arrowRight } from "@zerx-ui/core/glyphs";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/card.css";
  import { behavior } from "./adapter.svelte";
  import type { CardButtonProps } from "./card";
  import Icon from "./Icon.svelte";

  let {
    variant,
    href,
    external,
    icon,
    iconPosition,
    disabled,
    children,
    onClick,
    onclick,
    class: className,
    ref = $bindable(),
    ...rest
  }: CardButtonProps = $props();

  const options: CardButtonOptions = $derived({ variant, href, external, icon: !!icon, iconPosition, disabled });
  const view = $derived(cardButtonState(options));
  const attrs = $derived(cardButtonAttrs(options));
  // 链接忽略 `disabled`,按下反馈也照常。
  const press = behavior(cardButtonBehavior, () => ({ disabled: view.tag === "button" && disabled }));

  function click(event: Parameters<NonNullable<CardButtonProps["onclick"]>>[0]): void {
    onclick?.(event);
    onClick?.();
  }
</script>

{#snippet slot()}
  <span data-part="icon" aria-hidden="true">{@render icon?.()}</span>
{/snippet}

<svelte:element
  this={view.tag}
  bind:this={ref}
  {...rest}
  {...attrs}
  {...view.native}
  class={[attrs.class, className]}
  onclick={click}
  {@attach press}
>
  {#if view.iconSide === "start"}{@render slot()}{/if}
  <span data-part="label">{@render children?.()}</span>
  {#if view.iconSide === "end"}{@render slot()}{/if}
  {#if external}<span data-part="external" aria-hidden="true"><Icon glyph={arrowRight} /></span>{/if}
</svelte:element>
