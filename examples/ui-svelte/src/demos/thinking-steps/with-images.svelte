<script lang="ts">
  import {
    Button,
    ThinkingStep,
    ThinkingStepImage,
    ThinkingSteps,
    ThinkingStepsContent,
    ThinkingStepsHeader,
  } from "@zerx-ui/svelte";
  import { createPlayback } from "./playback.svelte.ts";
  import { screenshot } from "./screenshot.ts";

  const times = [400, 1800, 3400, 5000, 6000];

  const steps = [
    ["Opened the dashboard", "M14 4h6v6M20 4l-9 9M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4"],
    ["Captured the page", "M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM20 15l-4.5-4.5L6 20"],
    ["Inspected the chart", "M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20"],
    ["Reported the finding", "M5 12.5l4.5 4.5L19 7.5"],
  ] as const;

  const playback = createPlayback(times);
</script>

{#snippet glyph(d: string)}
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path {d} />
  </svg>
{/snippet}

<div style="display: flex; flex-direction: column; gap: 8px; width: 320px; max-width: 100%">
  <div style="display: flex; gap: 4px">
    <Button variant="ghost" size="compact" onClick={playback.toggle} disabled={playback.done}>
      {playback.playing ? "Pause" : "Play"}
    </Button>
    <Button variant="ghost" size="compact" onClick={playback.reset}>Reset</Button>
  </div>
  {#key playback.run}
    <ThinkingSteps>
      <ThinkingStepsHeader>Vision agent</ThinkingStepsHeader>
      <ThinkingStepsContent>
        {#each steps as [label, path], index (label)}
          <ThinkingStep
            {label}
            status={index >= playback.step ? "pending" : index === playback.step - 1 && !playback.done ? "active" : "complete"}
            isLast={index === Math.min(playback.step, steps.length) - 1}
          >
            {#snippet icon()}{@render glyph(path)}{/snippet}
            {#if index === 1}
              <ThinkingStepImage
                src={screenshot}
                alt="Dashboard with a bar chart"
                caption="The weekly chart drops its last label."
                delay={0.2}
              />
            {/if}
          </ThinkingStep>
        {/each}
      </ThinkingStepsContent>
    </ThinkingSteps>
  {/key}
</div>
