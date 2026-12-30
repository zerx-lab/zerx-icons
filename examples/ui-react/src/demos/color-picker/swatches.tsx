import { ColorPicker } from "@zerx-ui/react";

const swatches = ["#000000", "#FFFFFF", "#FF3B30", "#F0F0F0", "#E5E5E5", "#D0D0D0", "rgba(0,0,0,0.5)"];

export default function Swatches() {
  return <ColorPicker defaultValue="#6B97FF" swatches={swatches} />;
}
