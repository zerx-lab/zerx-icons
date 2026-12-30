import { Badge } from "@zerx-ui/react";

const runs = [
  ["green", "Passed"],
  ["blue", "Running"],
  ["gray", "Queued"],
  ["red", "Broken"],
] as const;

export default function Ghost() {
  return (
    <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "center", gap: 16, color: "var(--zx-muted-foreground)" }}>
      {runs.map(([color, label]) => (
        <Badge key={label} variant="ghost" color={color}>
          {label}
        </Badge>
      ))}
    </div>
  );
}
