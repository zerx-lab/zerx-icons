import { DatePicker } from "zerx-ui-nsh";
import { addDays, todayDate } from "../dates";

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
