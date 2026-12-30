import { Badge, type BadgeColor, type BadgeVariant, type Size } from "zerx-ui-nsh";

interface Props {
  variant?: BadgeVariant;
  size?: Size;
  color?: BadgeColor;
  label?: string;
}

export default function Playground(props: Props) {
  return (
    <Badge variant={props.variant ?? "solid"} size={props.size ?? "default"} color={props.color ?? "gray"}>
      {props.label ?? "Badge"}
    </Badge>
  );
}
