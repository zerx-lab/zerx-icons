import { Slider } from "@zerx-ui/react";

export default function DefaultDisabled() {
  return (
    <div style={{ width: 288 }}>
      <Slider size="default" label="Roundness" min={0} max={4} value={2} disabled />
    </div>
  );
}
