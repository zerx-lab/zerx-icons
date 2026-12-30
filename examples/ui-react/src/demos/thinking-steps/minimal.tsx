import { ThinkingStep, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader } from "@zerx-ui/react";

export default function Minimal() {
  return (
    <ThinkingSteps>
      <ThinkingStepsHeader />
      <ThinkingStepsContent>
        <ThinkingStep label="Ran a command" showIcon={false} />
        <ThinkingStep label="Done" showIcon={false} isLast />
      </ThinkingStepsContent>
    </ThinkingSteps>
  );
}
