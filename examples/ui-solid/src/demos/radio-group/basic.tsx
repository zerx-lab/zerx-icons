import { RadioGroup, RadioItem } from "@zerx-ui/solid";

export default function Basic() {
  return (
    <RadioGroup ariaLabel="Digest frequency" defaultValue="daily">
      <RadioItem value="daily" label="Daily" />
      <RadioItem value="weekly" label="Weekly" />
      <RadioItem value="monthly" label="Monthly" />
    </RadioGroup>
  );
}
