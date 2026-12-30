import { NumberField } from "@zerx-ui/solid";

export default function States() {
  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "12px", width: "176px" }}>
      <NumberField defaultValue={4} disabled ariaLabel="Columns" />
      <NumberField defaultValue={2} steppers={false} ariaLabel="Rows" />
    </div>
  );
}
