<script lang="ts">
  import type { Glyph } from "@zerx-ui/core/glyphs";
  import {
    Card,
    CardButton,
    CardDescription,
    CardFooter,
    CardGroup,
    CardHeader,
    CardImage,
    CardMedia,
    CardTitle,
    type CardButtonVariant,
    type CardOrientation,
  } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import art from "./art.svg";
  import { features } from "./features.ts";
  import logo from "./logo.svg";

  let {
    media = "icon",
    description = true,
    primaryButton = false,
    secondaryButton = false,
    ghostButton = false,
    orientation = "card",
    columns = "2",
    border = "none",
    separated = false,
    fluidHover = true,
    coloredIcon = false,
    selected = false,
  }: {
    media?: "icon" | "logo" | "image" | "none";
    description?: boolean;
    primaryButton?: boolean;
    secondaryButton?: boolean;
    ghostButton?: boolean;
    orientation?: CardOrientation;
    columns?: "1" | "2" | "3";
    border?: "none" | "outlined";
    separated?: boolean;
    fluidHover?: boolean;
    coloredIcon?: boolean;
    selected?: boolean;
  } = $props();

  const open = () => undefined;

  let chosen = $state.raw<readonly number[]>([1]);
  const inline = $derived(orientation === "inline");
  const cards = $derived(Array.from({ length: columns === "3" ? 6 : 4 }, (_, at) => features[at % features.length]!));
  const accent = $derived(coloredIcon && !fluidHover);
  const buttons = $derived.by(() => {
    const list: (readonly [CardButtonVariant, string])[] = [];
    if (primaryButton) list.push(["primary", "Start"]);
    if (secondaryButton) list.push(["secondary", "Details"]);
    if (ghostButton) list.push(["ghost", "Open"]);
    // 横向且无图时按钮在行尾:primary 贴末端。
    if (inline && media !== "image") list.reverse();
    return list;
  });

  function toggle(index: number): void {
    if (!selected) return;
    chosen = chosen.includes(index) ? chosen.filter((at) => at !== index) : [...chosen, index];
  }
</script>

{#snippet picture()}
  <CardImage src={art} />
{/snippet}

{#snippet mediaPart(glyph: Glyph)}
  {#if media === "icon"}
    <CardMedia {accent}>
      {#snippet icon()}<Icon {glyph} />{/snippet}
    </CardMedia>
  {:else if media === "logo"}
    <CardMedia {logo} size={32} />
  {/if}
{/snippet}

<div style="width: 100%; max-width: 560px">
  <CardGroup
    {orientation}
    columns={inline ? 1 : Number(columns)}
    {border}
    separated={separated || media === "image"}
    {fluidHover}
  >
    {#each cards as feature, index}
      <Card
        image={media === "image" ? picture : undefined}
        selected={selected && chosen.includes(index)}
        onClick={() => toggle(index)}
      >
        {#if inline}{@render mediaPart(feature.icon)}{/if}
        <CardHeader>
          {#if !inline}{@render mediaPart(feature.icon)}{/if}
          <CardTitle>{feature.title}</CardTitle>
          {#if description}<CardDescription>{feature.description}</CardDescription>{/if}
        </CardHeader>
        {#if buttons.length > 0}
          <CardFooter>
            {#each buttons as [variant, label] (variant)}
              <CardButton {variant} onClick={open}>{label}</CardButton>
            {/each}
          </CardFooter>
        {/if}
      </Card>
    {/each}
  </CardGroup>
</div>
