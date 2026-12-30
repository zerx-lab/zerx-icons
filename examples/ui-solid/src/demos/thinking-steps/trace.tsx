import { Button, ThinkingStep, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader } from "@zerx-ui/solid";
import { createSignal, onCleanup, onMount, Show } from "solid-js";

const THINK_MS = 2400;

function Reasoning(props: { onReplay: () => void }) {
  const [running, setRunning] = createSignal(true);

  onMount(() => {
    const timer = setTimeout(() => setRunning(false), THINK_MS);
    onCleanup(() => clearTimeout(timer));
  });

  return (
    <div style={{ display: "flex", "flex-direction": "column", "align-items": "flex-start" }}>
      <ThinkingSteps running={running()}>
        <ThinkingStepsHeader meta={running() ? undefined : "12s"}>{running() ? "Thinking" : "Thought"}</ThinkingStepsHeader>
        <ThinkingStepsContent>
          The user wants the shortest path to a working build. The lockfile is already committed, so installing with it frozen
          avoids surprises, and the typecheck is the fastest signal that nothing is broken.
        </ThinkingStepsContent>
      </ThinkingSteps>
      <Button variant="ghost" size="compact" onClick={() => props.onReplay()} disabled={running()}>
        Think again
      </Button>
    </div>
  );
}

export default function Trace() {
  const [run, setRun] = createSignal(1);

  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "16px", width: "320px", "max-width": "100%" }}>
      <Show when={run()} keyed>
        {(_run) => <Reasoning onReplay={() => setRun(run() + 1)} />}
      </Show>
      <ThinkingSteps>
        <ThinkingStepsHeader meta="3 steps">Worked</ThinkingStepsHeader>
        <ThinkingStepsContent>
          <ThinkingStep label="Installed dependencies" meta="0.4s" />
          <ThinkingStep label="Opened the build guide" href="https://vite.dev/guide/build" />
          <ThinkingStep label="Typecheck failed" description="Two errors in src/theme.ts." status="error" isLast />
        </ThinkingStepsContent>
      </ThinkingSteps>
      <ThinkingSteps>
        <ThinkingStepsHeader meta="1 of 3 done">Plan</ThinkingStepsHeader>
        <ThinkingStepsContent>
          <ThinkingStep label="Reproduce the errors" />
          <ThinkingStep label="Fix the theme types" status="active" />
          <ThinkingStep label="Run the tests" status="upcoming" isLast />
        </ThinkingStepsContent>
      </ThinkingSteps>
    </div>
  );
}
