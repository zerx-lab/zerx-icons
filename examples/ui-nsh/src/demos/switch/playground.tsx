import { Switch } from "zerx-ui-nsh";

interface Props {
  label?: string;
  disabled?: boolean;
}

export default function Playground(props: Props) {
  return <Switch label={props.label ?? "Sync in background"} disabled={props.disabled ?? false} />;
}
