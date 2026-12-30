import { Button, ThinkingStep, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader } from "@zerx-ui/react";
import { useEffect, useState } from "react";

const THINK_MS = 2400;

function Reasoning({ onReplay }: { onReplay: () => void }) {
  const [running, setRunning] = useState(true);

  useEffect(() => {
    const timer = setTimeout(() => setRunning(false), THINK_MS);
    return () => clearTimeout(timer);
  }, []);

  return (
    <div style={{ display: "flex", flexDirection: "column", alignItems: "flex-start" }}>
      <ThinkingSteps running={running}>
        <ThinkingStepsHeader meta={running ? undefined : "12s"}>{running ? "Thinking" : "Thought"}</ThinkingStepsHeader>
        <ThinkingStepsContent>
          The user wants the shortest path to a working build. The lockfile is already committed, so installing with it frozen
          avoids surprises, and the typecheck is the fastest signal that nothing is broken.
        </ThinkingStepsContent>
      </ThinkingSteps>
      <Button variant="ghost" size="compact" onClick={onReplay} disabled={running}>
        Think again
      </Button>
    </div>
  );
}

export default function Trace() {
  const [run, setRun] = useState(0);

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 16, width: 320, maxWidth: "100%" }}>
      <Reasoning key={run} onReplay={() => setRun(run + 1)} />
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
