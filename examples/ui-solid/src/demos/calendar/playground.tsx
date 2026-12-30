import { addDays, todayDate, type WeekStart } from "@zerx-ui/core/date";
import { Calendar, type CalendarMode, type CalendarOrientation } from "@zerx-ui/solid";
import { mergeProps, Show } from "solid-js";

interface Props {
  mode?: CalendarMode;
  numberOfMonths?: "1" | "2";
  orientation?: CalendarOrientation;
  cellSize?: "auto" | "40" | "44" | "48";
  days?: "all" | "booked" | "weekdays";
  showWeekNumber?: boolean;
  showOutsideDays?: boolean;
  fill?: boolean;
  required?: boolean;
  weekStartsOn?: "auto" | "0" | "1" | "6";
}

const today = todayDate();
const rules = {
  all: {},
  booked: { booked: [4, 5, 6, 12, 19, 20].map((offset) => addDays(today, offset)), disabled: { before: today } },
  weekdays: { available: { dayOfWeek: [1, 2, 3, 4, 5] } },
};

export default function Playground(input: Props) {
  const props = mergeProps(
    {
      mode: "range" as const,
      numberOfMonths: "2" as const,
      orientation: "auto" as const,
      cellSize: "auto" as const,
      days: "all" as const,
      showWeekNumber: false,
      showOutsideDays: true,
      fill: false,
      required: false,
      weekStartsOn: "auto" as const,
    },
    input,
  );
  return (
    <Show when={props.mode} keyed>
      {(mode) => (
        <Calendar
          mode={mode}
          numberOfMonths={props.numberOfMonths === "2" ? 2 : 1}
          orientation={props.orientation}
          cellSize={props.cellSize === "auto" ? undefined : Number(props.cellSize)}
          showWeekNumber={props.showWeekNumber}
          showOutsideDays={props.showOutsideDays}
          fill={props.fill}
          required={props.required}
          weekStartsOn={props.weekStartsOn === "auto" ? undefined : (Number(props.weekStartsOn) as WeekStart)}
          {...rules[props.days]}
        />
      )}
    </Show>
  );
}
