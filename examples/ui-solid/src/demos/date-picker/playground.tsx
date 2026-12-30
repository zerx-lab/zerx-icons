import { addDays, todayDate } from "@zerx-ui/core/date";
import { weekendRange, type HourCycle } from "@zerx-ui/core/date-picker";
import { DatePicker, type CalendarOrientation } from "@zerx-ui/solid";
import { mergeProps, Show } from "solid-js";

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

export default function Playground(input: Props) {
  const props = mergeProps(
    {
      variant: "ghost" as const,
      mode: "single" as const,
      time: "timeRange" as const,
      step: "15" as const,
      hourCycle: "auto" as const,
      presets: false,
      numberOfMonths: "2" as const,
      orientation: "auto" as const,
      days: "all" as const,
      showWeekNumber: false,
      size: "auto" as const,
      clearable: true,
      typeable: false,
      fitLabel: false,
      placeholder: "",
      disabled: false,
    },
    input,
  );
  return (
    // The time fields depend on which initial props are present.
    <Show when={`${props.mode}-${props.time}`} keyed>
      {(_) => (
        <DatePicker
          variant={props.variant}
          mode={props.mode}
          {...(props.time === "time" && { defaultTime: "11:00" })}
          {...(props.time === "timeRange" && { defaultTimeRange: { start: "11:00", end: "12:45" } })}
          step={Number(props.step)}
          hourCycle={props.hourCycle === "auto" ? undefined : (Number(props.hourCycle) as HourCycle)}
          presets={props.presets ? shortcuts : undefined}
          numberOfMonths={props.mode === "range" ? (props.numberOfMonths === "2" ? 2 : 1) : 1}
          orientation={props.orientation}
          {...(props.days === "booked" && { booked, disabledDays: { before: today } })}
          showWeekNumber={props.showWeekNumber}
          size={props.size === "auto" ? undefined : props.size}
          clearable={props.clearable}
          typeable={props.typeable}
          fitLabel={props.fitLabel}
          placeholder={props.placeholder || undefined}
          disabled={props.disabled}
        />
      )}
    </Show>
  );
}
