<script lang="ts">
  import { Button, Tooltip, type TooltipSide } from "@zerx-ui/svelte";

  let {
    content = "Save your changes",
    shortcut = "",
    side = "top",
    sideOffset = 8,
    delayDuration = 200,
    followCursor = "none",
    hoverable = true,
  }: {
    content?: string;
    shortcut?: string;
    side?: TooltipSide;
    sideOffset?: number;
    delayDuration?: number;
    followCursor?: "none" | "x" | "y";
    hoverable?: boolean;
  } = $props();
</script>

<Tooltip
  {content}
  {shortcut}
  {side}
  {sideOffset}
  {delayDuration}
  followCursor={followCursor === "none" ? undefined : followCursor}
  {hoverable}
>
  {#snippet child(props)}
    <Button {...props} variant="secondary">Hover me</Button>
  {/snippet}
</Tooltip>
