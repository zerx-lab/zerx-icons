import { Slider } from "@zerx-ui/solid";

export default function NonUniformSteps() {
  return (
    <div style={{ width: "288px" }}>
      <Slider
        label="Rating"
        steps={[0.1, 0.5, 0.7, 1.1, 1.3]}
        defaultValue={0.7}
        showSteps
        formatValue={(value) => `${value} A`}
      />
    </div>
  );
}
