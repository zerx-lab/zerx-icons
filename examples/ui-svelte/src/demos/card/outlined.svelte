<script lang="ts">
  import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardMedia, CardTitle } from "@zerx-ui/svelte";
  import { features } from "./features.ts";
  import logo from "./logo.svg";

  const open = () => undefined;
</script>

<div style="width: 100%; max-width: 520px">
  <CardGroup orientation="inline" border="outlined">
    {#each features as { title, description } (title)}
      <Card onClick={open}>
        <CardMedia {logo} />
        <CardHeader>
          <CardTitle>{title}</CardTitle>
          <CardDescription>{description}</CardDescription>
        </CardHeader>
        <CardFooter>
          <CardButton variant="primary" onClick={open}>Start</CardButton>
        </CardFooter>
      </Card>
    {/each}
  </CardGroup>
</div>
