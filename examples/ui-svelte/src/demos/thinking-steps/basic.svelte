<script lang="ts">
  import { ThinkingStep, ThinkingStepDetails, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader } from "@zerx-ui/svelte";

  const files = [
    "Read docs/overview.md",
    "Read docs/motion.md",
    "Read docs/tokens.md",
    "Read src/spring.ts",
    "Read src/collapse.ts",
    "Read src/highlight.ts",
  ];
</script>

{#snippet glyph(d: string)}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path {d} />
  </svg>
{/snippet}

<ThinkingSteps>
  <ThinkingStepsHeader />
  <ThinkingStepsContent>
    <ThinkingStep label="Searched the web">
      {#snippet icon()}{@render glyph("M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20")}{/snippet}
    </ThinkingStep>
    <ThinkingStep label="Read 3 pages">
      {#snippet icon()}{@render glyph("M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18")}{/snippet}
      <ThinkingStepDetails summary="Opened 6 files" details={files} />
    </ThinkingStep>
    <ThinkingStep label="Done" isLast>
      {#snippet icon()}{@render glyph("M5 12.5l4.5 4.5L19 7.5")}{/snippet}
    </ThinkingStep>
  </ThinkingStepsContent>
</ThinkingSteps>
