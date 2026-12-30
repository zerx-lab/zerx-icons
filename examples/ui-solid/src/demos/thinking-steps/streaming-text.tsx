import { Button, ThinkingStep, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader, type ThinkingStepStatus } from "@zerx-ui/solid";
import { createEffect, createMemo, createSignal, For, onCleanup, Show } from "solid-js";
import { createPlayback } from "./playback.ts";

const times = [400, 6000, 12000, 18000, 24000, 30000, 32000];
/** 每个字符的间隔(ms)。 */
const TYPE_MS = 20;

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

function Typed(props: { text: string; status: ThinkingStepStatus; playing: boolean }) {
  const [length, setLength] = createSignal(0);
  const typing = createMemo(() => props.status === "active" && props.playing && length() < props.text.length);

  createEffect(() => {
    if (!typing()) return;
    const timer = setInterval(() => setLength((value) => value + 1), TYPE_MS);
    onCleanup(() => clearInterval(timer));
  });

  return <>{props.status === "complete" ? props.text : props.text.slice(0, length())}</>;
}

export default function StreamingText() {
  const { step, playing, run, done, toggle, reset } = createPlayback(times);

  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "8px", width: "320px", "max-width": "100%" }}>
      <div style={{ display: "flex", gap: "4px" }}>
        <Button variant="ghost" size="compact" onClick={toggle} disabled={done()}>
          {playing() ? "Pause" : "Play"}
        </Button>
        <Button variant="ghost" size="compact" onClick={reset}>
          Reset
        </Button>
      </div>
      <Show when={run()} keyed>
        {(_run) => (
          <ThinkingSteps>
            <ThinkingStepsHeader>Reasoning</ThinkingStepsHeader>
            <ThinkingStepsContent>
              <For each={steps}>
                {([label, description], index) => {
                  const status = (): ThinkingStepStatus =>
                    index() >= step() ? "pending" : index() === step() - 1 && !done() ? "active" : "complete";
                  return (
                    <ThinkingStep
                      label={label}
                      status={status()}
                      showIcon={false}
                      isLast={index() === Math.min(step(), steps.length) - 1}
                    >
                      <div>
                        <Typed text={description} status={status()} playing={playing()} />
                      </div>
                    </ThinkingStep>
                  );
                }}
              </For>
            </ThinkingStepsContent>
          </ThinkingSteps>
        )}
      </Show>
    </div>
  );
}
