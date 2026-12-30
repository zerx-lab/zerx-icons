import { NumberField } from "@zerx-ui/react";

export default function States() {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 12, width: 176 }}>
      <NumberField defaultValue={4} disabled ariaLabel="Columns" />
      <NumberField defaultValue={2} steppers={false} ariaLabel="Rows" />
    </div>
  );
}
