<script lang="ts">
  import {
    Button,
    ThinkingStep,
    ThinkingStepDetails,
    ThinkingStepImage,
    ThinkingStepSource,
    ThinkingStepSources,
    ThinkingSteps,
    ThinkingStepsContent,
    ThinkingStepsHeader,
    type ThinkingStepStatus,
  } from "@zerx-ui/svelte";
  import { createPlayback } from "./playback.svelte.ts";
  import { screenshot } from "./screenshot.ts";

  const search = "M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20";
  const page = "M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18";
  const picture = "M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM20 15l-4.5-4.5L6 20";
  const pencil = "M5 15L15.5 4.5a2.12 2.12 0 0 1 3 3L8 18l-4 1zM13.5 6.5l3 3";
  const check = "M5 12.5l4.5 4.5L19 7.5";

  const times = [400, 1600, 2800, 3800, 5000, 6200, 7200];

  const playback = createPlayback(times);
  const status = (index: number): ThinkingStepStatus =>
    index >= playback.step ? "pending" : index === playback.step - 1 && !playback.done ? "active" : "complete";
  const last = $derived(Math.min(playback.step, 6) - 1);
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
      <ThinkingStepsHeader meta={playback.done ? "6 steps" : undefined}>Research agent</ThinkingStepsHeader>
      <ThinkingStepsContent>
        <ThinkingStep label="Searched for prior work" status={status(0)} isLast={last === 0}>
          {#snippet icon()}{@render glyph(search)}{/snippet}
          <ThinkingStepSources>
            <ThinkingStepSource>arxiv.org</ThinkingStepSource>
            <ThinkingStepSource color="blue" delay={0.05}>nngroup.com</ThinkingStepSource>
            <ThinkingStepSource color="violet" delay={0.1}>web.dev</ThinkingStepSource>
          </ThinkingStepSources>
        </ThinkingStep>
        <ThinkingStep label="Read the two closest papers" status={status(1)} isLast={last === 1}>
          {#snippet icon()}{@render glyph(page)}{/snippet}
          <ThinkingStepDetails summary="Opened 2 files" details={["Read motion-perception.pdf", "Read response-times.pdf"]} />
        </ThinkingStep>
        <ThinkingStep
          label="Compared the findings"
          description="Both agree that feedback under 100ms feels immediate."
          status={status(2)}
          isLast={last === 2}
        >
          {#snippet icon()}{@render glyph(check)}{/snippet}
        </ThinkingStep>
        <ThinkingStep label="Checked the product" status={status(3)} isLast={last === 3}>
          {#snippet icon()}{@render glyph(picture)}{/snippet}
          <ThinkingStepImage src={screenshot} alt="Dashboard with a bar chart" caption="Current dashboard" delay={0.2} />
        </ThinkingStep>
        <ThinkingStep label="Drafted the summary" status={status(4)} isLast={last === 4}>
          {#snippet icon()}{@render glyph(pencil)}{/snippet}
        </ThinkingStep>
        <ThinkingStep label="Done" status={status(5)} isLast>
          {#snippet icon()}{@render glyph(check)}{/snippet}
        </ThinkingStep>
      </ThinkingStepsContent>
    </ThinkingSteps>
  {/key}
</div>
