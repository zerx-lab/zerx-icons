import { NumberField, NumberFieldGroup, NumberFieldScrubArea } from "@zerx-ui/solid";

export default function ScrubLabel() {
  return (
    <div style={{ display: "flex", "flex-direction": "column", "align-items": "center", gap: "16px" }}>
      <p
        class="zx-type-body"
        style={{ "max-width": "320px", margin: 0, color: "var(--zx-muted-foreground)", "text-align": "center" }}
      >
        Drag the label sideways to change the value, one step every 4px. Hold Shift for steps of ten, Alt for tenths.
      </p>
      <div style={{ width: "176px" }}>
        <NumberField
          defaultValue={200}
          min={0}
          max={1000}
          step={10}
          format={{ style: "unit", unit: "millisecond" }}
        >
          <NumberFieldScrubArea>Duration</NumberFieldScrubArea>
          <NumberFieldGroup />
        </NumberField>
      </div>
    </div>
  );
}
