import { Slider } from "@zerx-ui/react";

export default function Scrubber() {
  return (
    <div style={{ width: 288 }}>
      <Slider
        size="default"
        variant="scrubber"
        label="Volume"
        defaultValue={50}
        formatValue={(value) => `${value}%`}
      />
    </div>
  );
}
