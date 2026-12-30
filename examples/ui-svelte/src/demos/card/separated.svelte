<script lang="ts">
  import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardImage, CardTitle } from "@zerx-ui/svelte";
  import art from "./art.svg";
  import { features } from "./features.ts";

  const open = () => undefined;
</script>

<div style="width: 100%; max-width: 560px">
  <CardGroup orientation="inline" separated>
    {#each features as { title, description } (title)}
      <Card onClick={open}>
        {#snippet image()}<CardImage src={art} />{/snippet}
        <CardHeader>
          <CardTitle>{title}</CardTitle>
          <CardDescription>{description}</CardDescription>
        </CardHeader>
        <CardFooter>
          <CardButton variant="primary" onClick={open}>Start</CardButton>
          <CardButton variant="secondary" onClick={open}>Details</CardButton>
          <CardButton onClick={open}>Open</CardButton>
        </CardFooter>
      </Card>
    {/each}
  </CardGroup>
</div>
