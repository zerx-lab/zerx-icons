import { ThinkingStep, ThinkingStepDetails, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader } from "@zerx-ui/solid";

function Icon(props: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
      <path d={props.d} />
    </svg>
  );
}

const files = [
  "Read docs/overview.md",
  "Read docs/motion.md",
  "Read docs/tokens.md",
  "Read src/spring.ts",
  "Read src/collapse.ts",
  "Read src/highlight.ts",
];

export default function Basic() {
  return (
    <ThinkingSteps>
      <ThinkingStepsHeader />
      <ThinkingStepsContent>
        <ThinkingStep label="Searched the web" icon={<Icon d="M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20" />} />
        <ThinkingStep label="Read 3 pages" icon={<Icon d="M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18" />}>
          <ThinkingStepDetails summary="Opened 6 files" details={files} />
        </ThinkingStep>
        <ThinkingStep label="Done" icon={<Icon d="M5 12.5l4.5 4.5L19 7.5" />} isLast />
      </ThinkingStepsContent>
    </ThinkingSteps>
  );
}
