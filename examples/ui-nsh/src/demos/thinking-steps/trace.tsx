import { cleanup, signal, View } from "nsh";
import { Button, ThinkingStep, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader } from "zerx-ui-nsh";

const THINK_MS = 2400;

function Reasoning(props: { onReplay: () => void }) {
  const running = signal(true);
  const timer = setTimeout(() => running.set(false), THINK_MS);
  cleanup(() => clearTimeout(timer));

  return (
    <View class="items-start">
      <ThinkingSteps running={running()}>
        <ThinkingStepsHeader meta={running() ? undefined : "12s"}>{running() ? "Thinking" : "Thought"}</ThinkingStepsHeader>
        <ThinkingStepsContent>
          The user wants the shortest path to a working build. The lockfile is already committed, so installing with it frozen
          avoids surprises, and the typecheck is the fastest signal that nothing is broken.
        </ThinkingStepsContent>
      </ThinkingSteps>
      <Button variant="ghost" size="compact" onClick={props.onReplay} disabled={running()}>
        Think again
      </Button>
    </View>
  );
}

export default function Trace() {
  const run = signal(0);

  return (
    <View class="w-[320px] max-w-full gap-4">
      <Each of={[run()]}>{() => <Reasoning onReplay={() => run.set(run() + 1)} />}</Each>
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
    </View>
  );
}
