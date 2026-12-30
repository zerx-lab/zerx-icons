import { Button, ThinkingStep, ThinkingStepImage, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader } from "@zerx-ui/react";
import { usePlayback } from "./playback.ts";
import { screenshot } from "./screenshot.ts";

function Icon({ d }: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round">
      <path d={d} />
    </svg>
  );
}

const times = [400, 1800, 3400, 5000, 6000];

const steps = [
  ["Opened the dashboard", "M14 4h6v6M20 4l-9 9M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4"],
  ["Captured the page", "M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM20 15l-4.5-4.5L6 20"],
  ["Inspected the chart", "M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20"],
  ["Reported the finding", "M5 12.5l4.5 4.5L19 7.5"],
] as const;

export default function WithImages() {
  const { step, playing, run, done, toggle, reset } = usePlayback(times);

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 8, width: 320, maxWidth: "100%" }}>
      <div style={{ display: "flex", gap: 4 }}>
        <Button variant="ghost" size="compact" onClick={toggle} disabled={done}>
          {playing ? "Pause" : "Play"}
        </Button>
        <Button variant="ghost" size="compact" onClick={reset}>
          Reset
        </Button>
      </div>
      <ThinkingSteps key={run}>
        <ThinkingStepsHeader>Vision agent</ThinkingStepsHeader>
        <ThinkingStepsContent>
          {steps.map(([label, path], index) => (
            <ThinkingStep
              key={label}
              label={label}
              icon={<Icon d={path} />}
              status={index >= step ? "pending" : index === step - 1 && !done ? "active" : "complete"}
              isLast={index === Math.min(step, steps.length) - 1}
            >
              {index === 1 && (
                <ThinkingStepImage
                  src={screenshot}
                  alt="Dashboard with a bar chart"
                  caption="The weekly chart drops its last label."
                  delay={0.2}
                />
              )}
            </ThinkingStep>
          ))}
        </ThinkingStepsContent>
      </ThinkingSteps>
    </div>
  );
}
