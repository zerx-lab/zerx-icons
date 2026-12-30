import { Slider } from "@zerx-ui/solid";

export default function Compact() {
  return (
    <div style={{ width: "288px" }}>
      <Slider size="compact" defaultValue={25} />
    </div>
  );
}
