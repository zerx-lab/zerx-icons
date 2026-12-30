import { Badge } from "@zerx-ui/react";

export const badges = [
  ["violet", "Design"],
  ["amber", "Research"],
  ["green", "Stable"],
  ["blue", "Docs"],
  ["rose", "Urgent"],
] as const;

export default function Solid() {
  return (
    <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "center", gap: 8 }}>
      {badges.map(([color, label]) => (
        <Badge key={label} color={color}>
          {label}
        </Badge>
      ))}
    </div>
  );
}
