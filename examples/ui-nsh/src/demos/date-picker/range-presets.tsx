import { DatePicker } from "zerx-ui-nsh";
import { addDays, todayDate, weekendRange } from "../dates";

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
