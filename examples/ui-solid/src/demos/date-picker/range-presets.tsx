import { addDays, todayDate } from "@zerx-ui/core/date";
import { weekendRange } from "@zerx-ui/core/date-picker";
import { DatePicker } from "@zerx-ui/solid";

const today = todayDate();
const presets = [
  { label: "Next 7 days", range: { from: today, to: addDays(today, 6) } },
  { label: "Next 14 days", range: { from: today, to: addDays(today, 13) } },
  { label: "Next 30 days", range: { from: today, to: addDays(today, 29) } },
  { label: "This weekend", range: weekendRange(today) },
];

export default function RangePresets() {
  return <DatePicker mode="range" ariaLabel="Report period" presets={presets} />;
}
