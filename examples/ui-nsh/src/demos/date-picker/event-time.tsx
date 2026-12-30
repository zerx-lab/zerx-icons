import { DatePicker } from "zerx-ui-nsh";
import { todayDate } from "../dates";

export default function EventTime() {
  return (
    <DatePicker
      variant="ghost"
      ariaLabel="Event"
      defaultValue={todayDate()}
      defaultTimeRange={{ start: "11:00", end: "12:45" }}
    />
  );
}
