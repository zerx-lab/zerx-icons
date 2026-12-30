import { ThinkingStep, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader, type ThinkingStepStatus } from "@zerx-ui/react";

interface Props {
  running?: boolean;
  meta?: string;
  showIcon?: boolean;
  status?: ThinkingStepStatus;
}

function Icon({ d }: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round">
      <path d={d} />
    </svg>
  );
}

export default function Playground({ running = false, meta = "12s", showIcon = true, status = "complete" }: Props) {
  return (
    <ThinkingSteps running={running || undefined}>
      <ThinkingStepsHeader meta={meta || undefined} />
      <ThinkingStepsContent>
        <ThinkingStep
          label="Searched the web"
          showIcon={showIcon}
          icon={<Icon d="M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20" />}
        />
        <ThinkingStep
          label="Read 3 pages"
          showIcon={showIcon}
          icon={<Icon d="M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18" />}
        />
        <ThinkingStep
          label={status === "error" ? "Writing failed" : "Wrote the answer"}
          status={status}
          showIcon={showIcon}
          icon={<Icon d="M5 12.5l4.5 4.5L19 7.5" />}
          isLast
        />
      </ThinkingStepsContent>
    </ThinkingSteps>
  );
}
