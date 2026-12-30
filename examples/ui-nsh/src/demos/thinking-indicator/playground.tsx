import { ThinkingIndicator } from "zerx-ui-nsh";

interface Props {
  showIcon?: boolean;
}

export default function Playground(props: Props) {
  return <ThinkingIndicator showIcon={props.showIcon ?? true} />;
}
