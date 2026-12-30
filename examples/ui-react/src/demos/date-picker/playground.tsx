import { addDays, todayDate } from "@zerx-ui/core/date";
import { weekendRange, type HourCycle } from "@zerx-ui/core/date-picker";
import { DatePicker, type CalendarOrientation } from "@zerx-ui/react";

interface Props {
  variant?: "outline" | "ghost";
  mode?: "single" | "range";
  time?: "none" | "time" | "timeRange";
  step?: "15" | "30" | "60";
  hourCycle?: "auto" | "12" | "24";
  presets?: boolean;
  numberOfMonths?: "1" | "2";
  orientation?: CalendarOrientation;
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

export default function Playground({
  variant = "ghost",
  mode = "single",
  time = "timeRange",
  step = "15",
  hourCycle = "auto",
  presets = false,
  numberOfMonths = "2",
  orientation = "auto",
  days = "all",
  showWeekNumber = false,
  size = "auto",
  clearable = true,
  typeable = false,
  fitLabel = false,
  placeholder = "",
  disabled = false,
}: Props) {
  return (
    <DatePicker
      // The time fields depend on which initial props are present.
      key={`${mode}-${time}`}
      variant={variant}
      mode={mode}
      {...(time === "time" && { defaultTime: "11:00" })}
      {...(time === "timeRange" && { defaultTimeRange: { start: "11:00", end: "12:45" } })}
      step={Number(step)}
      hourCycle={hourCycle === "auto" ? undefined : (Number(hourCycle) as HourCycle)}
      presets={presets ? shortcuts : undefined}
      numberOfMonths={mode === "range" ? (numberOfMonths === "2" ? 2 : 1) : 1}
      orientation={orientation}
      {...(days === "booked" && { booked, disabledDays: { before: today } })}
      showWeekNumber={showWeekNumber}
      size={size === "auto" ? undefined : size}
      clearable={clearable}
      typeable={typeable}
      fitLabel={fitLabel}
      placeholder={placeholder || undefined}
      disabled={disabled}
    />
  );
}
