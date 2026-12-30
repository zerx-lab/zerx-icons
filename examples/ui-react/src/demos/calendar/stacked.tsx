import { Calendar } from "@zerx-ui/react";

export default function Stacked() {
  return (
    <div style={{ height: 520, overflowY: "auto" }}>
      <Calendar mode="range" numberOfMonths={2} orientation="vertical" />
    </div>
  );
}
