import { Slider } from "@zerx-ui/solid";

export default function ValueDisplay() {
  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "24px", width: "288px" }}>
      <Slider label="Volume" valuePosition="left" defaultValue={40} />
      <Slider label="Volume" valuePosition="right" defaultValue={60} />
      <Slider valuePosition="tooltip" defaultValue={50} />
    </div>
  );
}
