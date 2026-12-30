<script lang="ts">
  import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardMedia, CardTitle } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import { features } from "./features.ts";

  const open = () => undefined;
</script>

<div style="width: 100%; max-width: 520px">
  <CardGroup orientation="inline">
    {#each features as { title, description, icon: glyph } (title)}
      <Card onClick={open}>
        <CardMedia>
          {#snippet icon()}<Icon {glyph} />{/snippet}
        </CardMedia>
        <CardHeader>
          <CardTitle>{title}</CardTitle>
          <CardDescription>{description}</CardDescription>
        </CardHeader>
        <CardFooter>
          <CardButton onClick={open}>Open</CardButton>
        </CardFooter>
      </Card>
    {/each}
  </CardGroup>
</div>
