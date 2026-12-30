import { Badge } from "@zerx-ui/react";
import { badges } from "./solid.tsx";

export default function Dot() {
  return (
    <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "center", gap: 8 }}>
      {badges.map(([color, label]) => (
        <Badge key={label} variant="dot" color={color}>
          {label}
        </Badge>
      ))}
    </div>
  );
}
