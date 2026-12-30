<script lang="ts">
  import { Card, CardDescription, CardGroup, CardHeader, CardMedia, CardTitle } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import { features } from "./features.ts";

  let selected = $state(1);
</script>

<div style="width: 100%; max-width: 520px">
  <CardGroup orientation="inline">
    {#each features as { title, description, icon: glyph }, index (title)}
      <Card label={title} selected={index === selected} onClick={() => (selected = index)}>
        <CardMedia>
          {#snippet icon()}<Icon {glyph} />{/snippet}
        </CardMedia>
        <CardHeader>
          <CardTitle>{title}</CardTitle>
          <CardDescription>{description}</CardDescription>
        </CardHeader>
      </Card>
    {/each}
  </CardGroup>
</div>
