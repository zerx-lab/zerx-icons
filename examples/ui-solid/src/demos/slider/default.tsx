import { Slider } from "@zerx-ui/solid";

export default function Default() {
  return (
    <div style={{ width: "288px" }}>
      <Slider size="default" label="Roundness" min={0} max={4} defaultValue={2} />
    </div>
  );
}
