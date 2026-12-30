import { Slider } from "@zerx-ui/react";

export default function Compact() {
  return (
    <div style={{ width: 288 }}>
      <Slider size="compact" defaultValue={25} />
    </div>
  );
}
