import { Calendar } from "zerx-ui-nsh";
import { addDays, todayDate } from "../dates";

export default function Range() {
  const today = todayDate();
  return <Calendar mode="range" numberOfMonths={2} defaultValue={{ from: addDays(today, 2), to: addDays(today, 8) }} />;
}
