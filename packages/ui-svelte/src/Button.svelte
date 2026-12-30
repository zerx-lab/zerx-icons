<script lang="ts">
  import { buttonAttrs, buttonBehavior, buttonState, type ButtonOptions } from "@zerx-ui/core/button";
  import { kbdAttrs, kbdGroupAttrs } from "@zerx-ui/core/kbd";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/button.css";
  import { behavior } from "./adapter.svelte";
  import type { ButtonProps } from "./button";

  let {
    variant,
    size,
    loading = false,
    active = false,
    disabled = false,
    leadingIcon,
    trailingIcon,
    shortcut,
    href,
    external = false,
    type = "button",
    label,
    children,
    onClick,
    onclick,
    class: className,
    ref = $bindable(),
    ...rest
  }: ButtonProps = $props();

  const options: ButtonOptions = $derived({
    variant,
    size,
    loading,
    active,
    disabled,
    leadingIcon: !!leadingIcon,
    trailingIcon: !!trailingIcon,
    shortcut,
    href,
    external,
    type,
    label,
  });
  const view = $derived(buttonState(options));
  const attrs = $derived(buttonAttrs(options));
  const press = behavior(buttonBehavior, () => ({ disabled, loading }));

  function click(event: Parameters<NonNullable<ButtonProps["onclick"]>>[0]): void {
    onclick?.(event);
    onClick?.();
  }
</script>

<svelte:element
  this={view.tag}
  bind:this={ref}
  {...attrs}
  {...rest}
  {...view.native}
  class={[attrs.class, className]}
  onclick={click}
  {@attach press}
>
  <span data-part="surface" aria-hidden="true"></span>
  <span data-part="content">
    {#if view.iconOnly}
      <span data-part="icon">{@render children?.()}</span>
    {:else}
      {#if view.leadingIcon}
        <span data-part="leading-icon" aria-hidden="true">{@render leadingIcon?.()}</span>
      {/if}
      <span data-part="label">{@render children?.()}</span>
      {#if view.trailingIcon}
        <span data-part="trailing-icon" aria-hidden="true">{@render trailingIcon?.()}</span>
      {/if}
      {#if view.caps.length}
        <span data-part="shortcut" {...kbdGroupAttrs()} dir="ltr" aria-hidden="true">
          {#each view.caps as cap, index (`${cap}-${index}`)}
            <kbd {...kbdAttrs({ tone: view.capTone, text: cap })}>{cap}</kbd>
          {/each}
        </span>
      {/if}
    {/if}
    {#if loading}
      <span data-part="spinner" aria-hidden="true">
        <svg viewBox="0 0 16 16"><g><circle cx="8" cy="8" r="6.25" pathLength="100" /></g></svg>
      </span>
    {/if}
  </span>
</svelte:element>
