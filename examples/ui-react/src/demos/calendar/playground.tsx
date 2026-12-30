import { addDays, todayDate, type WeekStart } from "@zerx-ui/core/date";
import { Calendar, type CalendarMode, type CalendarOrientation } from "@zerx-ui/react";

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

export default function Playground({
  mode = "range",
  numberOfMonths = "2",
  orientation = "auto",
  cellSize = "auto",
  days = "all",
  showWeekNumber = false,
  showOutsideDays = true,
  fill = false,
  required = false,
  weekStartsOn = "auto",
}: Props) {
  return (
    <Calendar
      key={mode}
      mode={mode}
      numberOfMonths={numberOfMonths === "2" ? 2 : 1}
      orientation={orientation}
      cellSize={cellSize === "auto" ? undefined : Number(cellSize)}
      showWeekNumber={showWeekNumber}
      showOutsideDays={showOutsideDays}
      fill={fill}
      required={required}
      weekStartsOn={weekStartsOn === "auto" ? undefined : (Number(weekStartsOn) as WeekStart)}
      {...rules[days]}
    />
  );
}
