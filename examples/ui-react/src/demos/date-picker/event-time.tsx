import { todayDate } from "@zerx-ui/core/date";
import { DatePicker } from "@zerx-ui/react";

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
