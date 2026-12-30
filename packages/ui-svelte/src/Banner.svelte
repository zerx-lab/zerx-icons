<script lang="ts">
  import { bannerDismissAttrs, bannerSurfaceAttrs } from "@zerx-ui/core/banner";
  import { close } from "@zerx-ui/core/glyphs";
  import { controllable } from "./adapter.svelte";
  import type { BannerProps } from "./banner";
  import BannerFrame from "./BannerFrame.svelte";
  import { bannerDescribedContext } from "./context";
  import Icon from "./Icon.svelte";

  let {
    dismissible,
    dismissLabel,
    open = $bindable(),
    defaultOpen = true,
    onOpenChange,
    onDismiss,
    role,
    status,
    children,
    ref = $bindable(),
    ...rest
  }: BannerProps = $props();

  const shown = controllable(
    () => open,
    (next) => {
      open = next;
    },
    () => defaultOpen,
    (next) => onOpenChange?.(next),
  );
  /** `BannerDescription` 挂着时操作区换到下方。 */
  let described = $state(false);
  bannerDescribedContext.set((next) => {
    described = next;
  });
</script>

<BannerFrame
  bind:ref
  {...rest}
  {status}
  open={shown.current}
  surface={bannerSurfaceAttrs({ status, role: role ?? undefined, described })}
>
  {@render children?.()}
  {#if dismissible}
    <button
      {...bannerDismissAttrs(dismissLabel)}
      onclick={() => {
        onDismiss?.();
        shown.current = false;
      }}
    >
      <Icon glyph={close} />
    </button>
  {/if}
</BannerFrame>
