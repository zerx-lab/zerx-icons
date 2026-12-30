import { RadioGroup, RadioItem } from "@zerx-ui/react";

interface Props {
  size?: "default" | "compact";
}

export default function Playground({ size = "default" }: Props) {
  return (
    <RadioGroup ariaLabel="Digest frequency" defaultValue="daily" size={size === "default" ? undefined : size}>
      <RadioItem value="daily" label="Daily" />
      <RadioItem value="weekly" label="Weekly" />
      <RadioItem value="monthly" label="Monthly" />
    </RadioGroup>
  );
}
