import { Badge, type BadgeColor, type BadgeSize, type BadgeVariant } from "@zerx-ui/solid";
import { mergeProps } from "solid-js";

interface Props {
  variant?: BadgeVariant;
  size?: BadgeSize;
  color?: BadgeColor;
  label?: string;
}

export default function Playground(input: Props) {
  const props = mergeProps(
    { variant: "solid" as const, size: "default" as const, color: "gray" as const, label: "Badge" },
    input,
  );

  return (
    <Badge variant={props.variant} size={props.size} color={props.color}>
      {props.label}
    </Badge>
  );
}
