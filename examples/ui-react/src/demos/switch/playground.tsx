import { Switch } from "@zerx-ui/react";

interface Props {
  label?: string;
  disabled?: boolean;
}

export default function Playground({ label = "Sync in background", disabled }: Props) {
  return <Switch label={label} disabled={disabled || undefined} />;
}
