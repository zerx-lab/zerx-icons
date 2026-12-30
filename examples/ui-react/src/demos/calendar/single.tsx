import { todayDate } from "@zerx-ui/core/date";
import { Calendar } from "@zerx-ui/react";

export default function Single() {
  return <Calendar defaultValue={todayDate()} />;
}
