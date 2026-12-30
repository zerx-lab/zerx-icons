<script lang="ts">
  import { cardGroupAttrs, cardGroupBehavior, cardGroupStyle, type CardGroupOptions } from "@zerx-ui/core/card";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/card.css";
  import { behavior } from "./adapter.svelte";
  import type { CardGroupProps } from "./card";
  import { cardGroupContext } from "./context";

  let {
    orientation = "card",
    columns = 1,
    border = "none",
    separated = false,
    fluidHover = true,
    children,
    class: className,
    style,
    ref = $bindable(),
    ...rest
  }: CardGroupProps = $props();

  const options: CardGroupOptions = $derived({ orientation, columns, border, separated, fluidHover });
  cardGroupContext.set(() => options);
  const attrs = $derived(cardGroupAttrs(options));
  const grouped = behavior(cardGroupBehavior, () => ({ fluidHover, columns, separated }));
</script>

<div
  bind:this={ref}
  {...rest}
  {...attrs}
  class={[attrs.class, className]}
  style={`--zx-card-columns: ${cardGroupStyle(options)["--zx-card-columns"]}; ${style ?? ""}`}
  {@attach grouped}
>
  {#if fluidHover}<div data-part="highlight" aria-hidden="true"></div>{/if}
  {@render children?.()}
</div>
