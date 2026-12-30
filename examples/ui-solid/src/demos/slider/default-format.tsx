import { Slider } from "@zerx-ui/solid";

const levels = ["Off", "Low", "Medium", "High", "Ultra"];

export default function DefaultFormat() {
  return (
    <div style={{ width: "288px" }}>
      <Slider
        size="default"
        label="Quality"
        min={0}
        max={4}
        defaultValue={2}
        formatValue={(value) => levels[value] ?? String(value)}
      />
    </div>
  );
}
