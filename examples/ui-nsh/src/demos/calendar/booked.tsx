import { Calendar } from "zerx-ui-nsh";
import { addDays, todayDate } from "../dates";

const today = todayDate();
const booked = [4, 5, 6, 12, 19, 20].map((offset) => addDays(today, offset));

export default function Booked() {
  return <Calendar mode="range" booked={booked} disabled={{ before: today }} />;
}
