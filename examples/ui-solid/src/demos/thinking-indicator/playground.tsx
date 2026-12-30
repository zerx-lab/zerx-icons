import { ThinkingIndicator } from "@zerx-ui/solid";

interface Props {
  showIcon?: boolean;
}

export default function Playground(props: Props) {
  return <ThinkingIndicator showIcon={props.showIcon} />;
}
