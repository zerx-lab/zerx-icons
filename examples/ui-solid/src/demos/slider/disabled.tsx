import { Slider } from "@zerx-ui/solid";

export default function Disabled() {
  return (
    <div style={{ width: "288px" }}>
      <Slider size="compact" defaultValue={50} disabled />
    </div>
  );
}
