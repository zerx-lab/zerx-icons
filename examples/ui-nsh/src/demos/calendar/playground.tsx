import { Calendar } from "zerx-ui-nsh";
import { addDays, todayDate } from "../dates";

interface Props {
  mode?: "single" | "range";
  numberOfMonths?: "1" | "2";
  orientation?: "auto" | "horizontal" | "vertical";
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

export default function Playground(props: Props) {
  return (
    <Calendar
      mode={props.mode ?? "range"}
      numberOfMonths={(props.numberOfMonths ?? "2") === "2" ? 2 : 1}
      orientation={props.orientation ?? "auto"}
      cellSize={(props.cellSize ?? "auto") === "auto" ? undefined : Number(props.cellSize)}
      showWeekNumber={props.showWeekNumber ?? false}
      showOutsideDays={props.showOutsideDays ?? true}
      fill={props.fill ?? false}
      required={props.required ?? false}
      weekStartsOn={(props.weekStartsOn ?? "auto") === "auto" ? undefined : Number(props.weekStartsOn)}
      {...rules[props.days ?? "all"]}
    />
  );
}
