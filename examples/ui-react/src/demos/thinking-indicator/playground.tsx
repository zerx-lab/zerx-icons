import { ThinkingIndicator } from "@zerx-ui/react";

interface Props {
  showIcon?: boolean;
}

export default function Playground({ showIcon = true }: Props) {
  return <ThinkingIndicator showIcon={showIcon} />;
}
