import { Slider } from "@zerx-ui/react";

export default function Format() {
  return (
    <div style={{ width: 288 }}>
      <Slider size="compact" label="Opacity" defaultValue={75} formatValue={(value) => `${value}%`} />
    </div>
  );
}
