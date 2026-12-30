import { RadioGroup, RadioItem } from "@zerx-ui/solid";

interface Props {
  size?: "default" | "compact";
}

export default function Playground(props: Props) {
  return (
    <RadioGroup
      ariaLabel="Digest frequency"
      defaultValue="daily"
      size={props.size === "compact" ? "compact" : undefined}
    >
      <RadioItem value="daily" label="Daily" />
      <RadioItem value="weekly" label="Weekly" />
      <RadioItem value="monthly" label="Monthly" />
    </RadioGroup>
  );
}
