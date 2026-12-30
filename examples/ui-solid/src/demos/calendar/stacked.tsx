import { Calendar } from "@zerx-ui/solid";

export default function Stacked() {
  return (
    <div style={{ height: "520px", "overflow-y": "auto" }}>
      <Calendar mode="range" numberOfMonths={2} orientation="vertical" />
    </div>
  );
}
