import { NumberField } from "@zerx-ui/solid";
import { createSignal } from "solid-js";

export default function MinMaxStep() {
  const [radius, setRadius] = createSignal<number | null>(8);
  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "8px", width: "176px" }}>
      <NumberField value={radius()} onValueChange={setRadius} min={0} max={24} step={2} ariaLabel="Corner radius" />
      <span style={{ color: "var(--zx-muted-foreground)", "font-size": "13px", "font-variant-numeric": "tabular-nums" }}>
        Value: {radius() ?? "empty"}
      </span>
    </div>
  );
}
