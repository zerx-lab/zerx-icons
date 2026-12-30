import { Slider } from "@zerx-ui/react";

export default function Range() {
  return (
    <div style={{ width: 288 }}>
      <Slider defaultValue={[25, 75]} />
    </div>
  );
}
