import { Slider } from "@zerx-ui/react";

export default function Disabled() {
  return (
    <div style={{ width: 288 }}>
      <Slider size="compact" defaultValue={50} disabled />
    </div>
  );
}
