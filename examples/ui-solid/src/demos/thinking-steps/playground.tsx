import { ThinkingStep, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader, type ThinkingStepStatus } from "@zerx-ui/solid";
import { mergeProps } from "solid-js";

interface Props {
  running?: boolean;
  meta?: string;
  showIcon?: boolean;
  status?: ThinkingStepStatus;
}

function Icon(props: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
      <path d={props.d} />
    </svg>
  );
}

export default function Playground(input: Props) {
  const props = mergeProps({ running: false, meta: "12s", showIcon: true, status: "complete" as const }, input);

  return (
    <ThinkingSteps running={props.running || undefined}>
      <ThinkingStepsHeader meta={props.meta || undefined} />
      <ThinkingStepsContent>
        <ThinkingStep
          label="Searched the web"
          showIcon={props.showIcon}
          icon={<Icon d="M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20" />}
        />
        <ThinkingStep
          label="Read 3 pages"
          showIcon={props.showIcon}
          icon={<Icon d="M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18" />}
        />
        <ThinkingStep
          label={props.status === "error" ? "Writing failed" : "Wrote the answer"}
          status={props.status}
          showIcon={props.showIcon}
          icon={<Icon d="M5 12.5l4.5 4.5L19 7.5" />}
          isLast
        />
      </ThinkingStepsContent>
    </ThinkingSteps>
  );
}
