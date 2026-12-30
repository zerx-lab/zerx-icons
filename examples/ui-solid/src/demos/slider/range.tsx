import { Slider } from "@zerx-ui/solid";

export default function Range() {
  return (
    <div style={{ width: "288px" }}>
      <Slider defaultValue={[25, 75]} />
    </div>
  );
}
