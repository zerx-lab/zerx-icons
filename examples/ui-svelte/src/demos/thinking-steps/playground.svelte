<script lang="ts">
  import {
    ThinkingStep,
    ThinkingSteps,
    ThinkingStepsContent,
    ThinkingStepsHeader,
    type ThinkingStepStatus,
  } from "@zerx-ui/svelte";

  let {
    running = false,
    meta = "12s",
    showIcon = true,
    status = "complete",
  }: { running?: boolean; meta?: string; showIcon?: boolean; status?: ThinkingStepStatus } = $props();
</script>

{#snippet glyph(d: string)}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path {d} />
  </svg>
{/snippet}

<ThinkingSteps running={running || undefined}>
  <ThinkingStepsHeader meta={meta || undefined} />
  <ThinkingStepsContent>
    <ThinkingStep label="Searched the web" {showIcon}>
      {#snippet icon()}{@render glyph("M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20")}{/snippet}
    </ThinkingStep>
    <ThinkingStep label="Read 3 pages" {showIcon}>
      {#snippet icon()}{@render glyph("M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18")}{/snippet}
    </ThinkingStep>
    <ThinkingStep label={status === "error" ? "Writing failed" : "Wrote the answer"} {status} {showIcon} isLast>
      {#snippet icon()}{@render glyph("M5 12.5l4.5 4.5L19 7.5")}{/snippet}
    </ThinkingStep>
  </ThinkingStepsContent>
</ThinkingSteps>
