<script lang="ts">
  import { Card, CardButton, CardContent, CardFeature, CardFooter, CardHeader, CardImage, CardTitle } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import art from "./art.svg";
  import { brush, grid } from "./features.ts";

  const open = () => undefined;

  let visible = $state(true);
</script>

{#if !visible}
  <CardButton variant="link" style="text-decoration-line: underline" onClick={() => (visible = true)}>
    Restore card
  </CardButton>
{:else}
  <div style="width: 100%; max-width: 300px">
    <Card
      dismissible
      onDismiss={() => (visible = false)}
      style="border: 1px solid color-mix(in oklab, var(--zx-border) 60%, transparent)"
    >
      {#snippet image()}<CardImage src={art} />{/snippet}
      <CardHeader>
        <CardTitle>Try the new Card</CardTitle>
      </CardHeader>
      <CardContent>
        <CardFeature title="Sharp at any size" description="Built from tokens, so light, dark and every radius match">
          {#snippet icon()}<Icon glyph={brush} />{/snippet}
        </CardFeature>
        <CardFeature title="Three layouts" description="Stacked, inline or grid from one set of parts">
          {#snippet icon()}<Icon glyph={grid} />{/snippet}
        </CardFeature>
      </CardContent>
      <CardFooter>
        <CardButton variant="primary" onClick={open}>Start</CardButton>
        <CardButton onClick={open}>Details</CardButton>
      </CardFooter>
    </Card>
  </div>
{/if}
