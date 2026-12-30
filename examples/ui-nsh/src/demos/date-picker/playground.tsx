import { DatePicker } from "zerx-ui-nsh";
import { addDays, todayDate, weekendRange } from "../dates";

interface Props {
  variant?: "outline" | "ghost";
  mode?: "single" | "range";
  time?: "none" | "time" | "timeRange";
  step?: "15" | "30" | "60";
  hourCycle?: "auto" | "12" | "24";
  presets?: boolean;
  numberOfMonths?: "1" | "2";
  orientation?: "auto" | "horizontal" | "vertical";
  days?: "all" | "booked";
  showWeekNumber?: boolean;
  size?: "auto" | "default" | "compact";
  clearable?: boolean;
  typeable?: boolean;
  fitLabel?: boolean;
  placeholder?: string;
  disabled?: boolean;
}

const today = todayDate();
const shortcuts = [
  { label: "Next 7 days", range: { from: today, to: addDays(today, 6) } },
  { label: "Next 14 days", range: { from: today, to: addDays(today, 13) } },
  { label: "Next 30 days", range: { from: today, to: addDays(today, 29) } },
  { label: "This weekend", range: weekendRange(today) },
];
const booked = [4, 5, 6, 12, 19, 20].map((offset) => addDays(today, offset));

export default function Playground(props: Props) {
  // Live 在属性变化时重建演示,时间分段随 `time` 出现或消失。
  const mode = props.mode ?? "single";
  const time = props.time ?? "timeRange";
  const hourCycle = props.hourCycle ?? "auto";
  return (
    <DatePicker
      variant={props.variant ?? "ghost"}
      mode={mode}
      defaultTime={time === "time" ? "11:00" : undefined}
      defaultTimeRange={time === "timeRange" ? { start: "11:00", end: "12:45" } : undefined}
      step={Number(props.step ?? "15")}
      hourCycle={hourCycle === "auto" ? undefined : Number(hourCycle)}
      presets={props.presets ? shortcuts : undefined}
      numberOfMonths={mode === "range" ? ((props.numberOfMonths ?? "2") === "2" ? 2 : 1) : 1}
      orientation={props.orientation ?? "auto"}
      booked={props.days === "booked" ? booked : undefined}
      disabledDays={props.days === "booked" ? { before: today } : undefined}
      showWeekNumber={props.showWeekNumber ?? false}
      size={(props.size ?? "auto") === "auto" ? undefined : (props.size as "default" | "compact")}
      clearable={props.clearable ?? true}
      typeable={props.typeable ?? false}
      fitLabel={props.fitLabel ?? false}
      placeholder={props.placeholder ?? ""}
      disabled={props.disabled ?? false}
    />
  );
}
