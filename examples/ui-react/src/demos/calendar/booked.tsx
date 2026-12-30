import { addDays, todayDate } from "@zerx-ui/core/date";
import { Calendar } from "@zerx-ui/react";

const today = todayDate();
const booked = [4, 5, 6, 12, 19, 20].map((offset) => addDays(today, offset));

export default function Booked() {
  return <Calendar mode="range" booked={booked} disabled={{ before: today }} />;
}
