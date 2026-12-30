<script lang="ts">
  import { buttonAttrs, buttonBehavior } from "@zerx-ui/core/button";
  import { toolbarItemAttrs } from "@zerx-ui/core/toolbar";
  import { attachmentProps, behavior, mergeProps, type ChildProps } from "./adapter.svelte";
  import Button from "./Button.svelte";
  import { toolbarContext } from "./context";
  import type { ToolbarButtonProps } from "./toolbar";
  import Tooltip from "./Tooltip.svelte";

  let {
    label,
    shortcut,
    child,
    leadingIcon,
    trailingIcon,
    loading,
    disabled,
    active,
    onclick,
    onClick,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: ToolbarButtonProps = $props();

  const toolbar = toolbarContext.get();

  const press = attachmentProps(behavior(buttonBehavior, () => ({ disabled, loading })));
  // 同时是下拉触发器时,菜单打开期间不叠 tooltip。
  const expanded = $derived(rest["aria-expanded"] === true || rest["aria-expanded"] === "true");

  function click(event: Parameters<NonNullable<ToolbarButtonProps["onclick"]>>[0]): void {
    onclick?.(event);
    onClick?.();
  }

  /** `child`:外观与按钮相同。 */
  function slotProps(tip: ChildProps): ChildProps {
    return mergeProps(
      tip,
      rest,
      toolbarItemAttrs(),
      { ...buttonAttrs({ variant: "ghost", disabled, loading, active, label }) },
      {
        class: className,
        "data-icon-only": label === undefined ? undefined : "",
        "aria-disabled": disabled ? "true" : undefined,
        onclick: click,
      },
      press,
    );
  }
</script>

{#snippet content()}
  <span data-part="surface" aria-hidden="true"></span><span data-part="content">
    {#if label === undefined}
      <span data-part="label">{@render children?.()}</span>
    {:else}
      <span data-part="icon">{@render children?.()}</span>
    {/if}
    {#if trailingIcon}
      <span data-part="trailing-icon" aria-hidden="true">{@render trailingIcon()}</span>
    {/if}
  </span>
{/snippet}

{#snippet element(tip: ChildProps)}
  {#if child}
    {@render child(slotProps(tip), content)}
  {:else if label !== undefined}
    <Button
      bind:ref
      {...mergeProps(tip, rest, toolbarItemAttrs())}
      variant="ghost"
      {label}
      data-icon-only=""
      leadingIcon={children}
      {trailingIcon}
      {loading}
      {disabled}
      {active}
      class={className}
      onclick={click}
    />
  {:else}
    <Button
      bind:ref
      {...mergeProps(tip, rest, toolbarItemAttrs())}
      variant="ghost"
      {leadingIcon}
      {trailingIcon}
      {shortcut}
      {loading}
      {disabled}
      {active}
      class={className}
      onclick={click}
    >
      {@render children?.()}
    </Button>
  {/if}
{/snippet}

{#if label === undefined}
  {@render element({})}
{:else}
  <Tooltip content={label} {shortcut} side={toolbar?.tooltipSide ?? "top"} open={expanded ? false : undefined}>
    {#snippet child(tip)}
      {@render element(tip)}
    {/snippet}
  </Tooltip>
{/if}
