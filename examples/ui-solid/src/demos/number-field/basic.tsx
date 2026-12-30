import { NumberField } from "@zerx-ui/solid";

export default function Basic() {
  return (
    <div style={{ width: "176px" }}>
      <NumberField defaultValue={3} min={1} ariaLabel="Seats" />
    </div>
  );
}
