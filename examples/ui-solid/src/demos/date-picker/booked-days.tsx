import { addDays, todayDate } from "@zerx-ui/core/date";
import { DatePicker } from "@zerx-ui/solid";

const today = todayDate();
const booked = [3, 4, 5, 11, 12].map((offset) => addDays(today, offset));

export default function BookedDays() {
  return (
    <DatePicker
      mode="range"
      ariaLabel="Stay"
      placeholder="Check in → check out"
      booked={booked}
      disabledDays={{ before: today }}
    />
  );
}
