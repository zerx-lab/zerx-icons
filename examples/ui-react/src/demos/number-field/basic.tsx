import { NumberField } from "@zerx-ui/react";

export default function Basic() {
  return (
    <div style={{ width: 176 }}>
      <NumberField defaultValue={3} min={1} ariaLabel="Seats" />
    </div>
  );
}
