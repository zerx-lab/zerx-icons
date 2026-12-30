import { todayDate } from "@zerx-ui/core/date";
import { Calendar } from "@zerx-ui/solid";

export default function Single() {
  return <Calendar defaultValue={todayDate()} />;
}
