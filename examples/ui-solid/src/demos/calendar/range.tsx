import { addDays, todayDate } from "@zerx-ui/core/date";
import { Calendar } from "@zerx-ui/solid";

export default function Range() {
  const today = todayDate();
  return <Calendar mode="range" numberOfMonths={2} defaultValue={{ from: addDays(today, 2), to: addDays(today, 8) }} />;
}
