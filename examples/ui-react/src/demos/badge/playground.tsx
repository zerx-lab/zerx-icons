import { Badge, type BadgeColor, type BadgeSize, type BadgeVariant } from "@zerx-ui/react";

interface Props {
  variant?: BadgeVariant;
  size?: BadgeSize;
  color?: BadgeColor;
  label?: string;
}

export default function Playground({ variant = "solid", size = "default", color = "gray", label = "Badge" }: Props) {
  return (
    <Badge variant={variant} size={size} color={color}>
      {label}
    </Badge>
  );
}
