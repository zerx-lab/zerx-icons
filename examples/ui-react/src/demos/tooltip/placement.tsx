import { Button, Tooltip } from "@zerx-ui/react";

const sides = [
  ["top", "Top"],
  ["right", "Right"],
  ["bottom", "Bottom"],
  ["left", "Left"],
] as const;

export default function Placement() {
  return (
    <div style={{ display: "flex", flexWrap: "wrap", gap: 8 }}>
      {sides.map(([side, label]) => (
        <Tooltip key={side} side={side} content={`On the ${side}`}>
          <Button variant="tertiary">{label}</Button>
        </Tooltip>
      ))}
    </div>
  );
}
