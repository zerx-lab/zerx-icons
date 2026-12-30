import { NumberField } from "@zerx-ui/react";
import { useState } from "react";

export default function MinMaxStep() {
  const [radius, setRadius] = useState<number | null>(8);
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 8, width: 176 }}>
      <NumberField value={radius} onValueChange={setRadius} min={0} max={24} step={2} ariaLabel="Corner radius" />
      <span style={{ color: "var(--zx-muted-foreground)", fontSize: 13, fontVariantNumeric: "tabular-nums" }}>
        Value: {radius ?? "empty"}
      </span>
    </div>
  );
}
