import { Slider } from "@zerx-ui/react";

export default function ValueDisplay() {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 24, width: 288 }}>
      <Slider label="Volume" valuePosition="left" defaultValue={40} />
      <Slider label="Volume" valuePosition="right" defaultValue={60} />
      <Slider valuePosition="tooltip" defaultValue={50} />
    </div>
  );
}
