<script lang="ts">
  import {
    Button,
    ThinkingStep,
    ThinkingSteps,
    ThinkingStepsContent,
    ThinkingStepsHeader,
    type ThinkingStepStatus,
  } from "@zerx-ui/svelte";
  import { createPlayback } from "./playback.svelte.ts";
  import Typed from "./Typed.svelte";

  const times = [400, 6000, 12000, 18000, 24000, 30000, 32000];

  const steps = [
    [
      "Understanding the request",
      "The question is how the three spring tiers differ and when each one applies. A short comparison with one concrete example per tier will answer it better than a long definition.",
    ],
    [
      "Collecting the constraints",
      "Every tier has its own entrance duration and a matching exit. Only the slowest one is allowed to bounce, and even that bounce is small enough to read as weight rather than play.",
    ],
    [
      "Looking for examples",
      "Hover fills and tooltips use the fast tier, selection indicators and switches use the moderate tier, and dialogs use the slow tier because the moving surface is large.",
    ],
    [
      "Checking the exceptions",
      "A few motions fall outside the three tiers, such as looping indicators and the recoil of a queued card. Each of them is listed by name and may not be reused elsewhere.",
    ],
    [
      "Drafting the answer",
      "Lead with the rule that size picks the tier, then give the three examples, then mention that exits never bounce and follow the tier of the entrance.",
    ],
    [
      "Reviewing the draft",
      "The draft is accurate and short. One sentence repeats the rule about size, so it can go. Reduced motion deserves a closing note because it changes all three tiers.",
    ],
  ] as const;

  const playback = createPlayback(times);
  const statusOf = (index: number): ThinkingStepStatus =>
    index >= playback.step ? "pending" : index === playback.step - 1 && !playback.done ? "active" : "complete";
</script>

<div style="display: flex; flex-direction: column; gap: 8px; width: 320px; max-width: 100%">
  <div style="display: flex; gap: 4px">
    <Button variant="ghost" size="compact" onClick={playback.toggle} disabled={playback.done}>
      {playback.playing ? "Pause" : "Play"}
    </Button>
    <Button variant="ghost" size="compact" onClick={playback.reset}>Reset</Button>
  </div>
  {#key playback.run}
    <ThinkingSteps>
      <ThinkingStepsHeader>Reasoning</ThinkingStepsHeader>
      <ThinkingStepsContent>
        {#each steps as [label, description], index (label)}
          <ThinkingStep
            {label}
            status={statusOf(index)}
            showIcon={false}
            isLast={index === Math.min(playback.step, steps.length) - 1}
          >
            <div>
              <Typed text={description} status={statusOf(index)} playing={playback.playing} />
            </div>
          </ThinkingStep>
        {/each}
      </ThinkingStepsContent>
    </ThinkingSteps>
  {/key}
</div>
