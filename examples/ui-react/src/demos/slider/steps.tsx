import { Slider } from "@zerx-ui/react";

export default function Steps() {
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 16, width: 288 }}>
      <Slider defaultValue={50} step={25} showSteps />
      <Slider defaultValue={50} step={10} showSteps />
    </div>
  );
}
