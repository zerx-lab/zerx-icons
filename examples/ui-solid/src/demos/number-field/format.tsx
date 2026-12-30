import { NumberField } from "@zerx-ui/solid";

export default function Format() {
  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "12px", width: "176px" }}>
      <NumberField defaultValue={24} min={0} format={{ style: "currency", currency: "USD" }} ariaLabel="Price" />
      <NumberField defaultValue={0.25} min={0} max={1} format={{ style: "percent" }} ariaLabel="Opacity" />
      <NumberField
        defaultValue={200}
        min={0}
        step={50}
        format={{ style: "unit", unit: "millisecond" }}
        ariaLabel="Duration"
      />
    </div>
  );
}
