import { Slider } from "@zerx-ui/react";

export default function Default() {
  return (
    <div style={{ width: 288 }}>
      <Slider size="default" label="Roundness" min={0} max={4} defaultValue={2} />
    </div>
  );
}
