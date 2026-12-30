import { Slider } from "@zerx-ui/solid";

export default function Scrubber() {
  return (
    <div style={{ width: "288px" }}>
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
