import { Slider } from "@zerx-ui/solid";

export default function Format() {
  return (
    <div style={{ width: "288px" }}>
      <Slider size="compact" label="Opacity" defaultValue={75} formatValue={(value) => `${value}%`} />
    </div>
  );
}
